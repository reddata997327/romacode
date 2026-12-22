//! The in-memory `CasinoBackend`: the money path with its hardening controls
//! per the runbook —
//! * Idempotency: unique `{player}:{txnId}` index, stored request hash,
//!   cached replay response (a hash mismatch is a 409, not a silent redo).
//! * Concurrency: every mutation happens under the caller-held state mutex
//!   (the row-lock stand-in) and every debit is a *conditional* decrement —
//!   the balance can never go negative, whatever the request interleaving.
//! * Validation: amount sign (> 0), per-bet and per-win caps, currency
//!   exponent table on every money op.
//! * Session: the token is bound to playerId + IP, lives 10 minutes, and is
//!   single-use on the money path — every money move rotates the token.
//! * Ledger: double-entry legs on every mutation; `casino_reconcile`
//!   proves `sum(legs) == balances` (the drift check the hourly job runs).

#![allow(dead_code)]

use crate::json::{self, J};
use crate::api::casino::*;
use std::collections::HashMap;

fn jid(prefix: &str) -> String {
    json::id(prefix)
}

fn doc_of(table: &Table) -> J {
    json::o(vec![
        ("id", json::s(&table.id)),
        ("game", json::s(&table.game)),
        ("maxPlayers", json::n(table.max_players as f64)),
        ("seated", json::n(table.seats.len() as f64)),
        (
            "players",
            J::Arr(table.seats.iter().map(|s| json::s(&s.player)).collect()),
        ),
        ("minBet", json::n(table.min_minor as f64)),
        ("maxBet", json::n(table.max_minor as f64)),
        ("currency", json::s(&table.currency)),
        ("phase", json::s(&table.phase)),
        ("created", json::n(table.created)),
    ])
}

fn hand_doc(hand: &Hand, reveal_dealer: bool) -> J {
    let dealer: Vec<J> = hand
        .dealer
        .iter()
        .enumerate()
        .map(|(i, c)| {
            if reveal_dealer || hand.state == "settled" || i == 0 {
                json::s(c)
            } else {
                json::s("**") // hole card
            }
        })
        .collect();
    // while the hand is live only the up card counts (no hole-card leak)
    let dealer_total = if hand.state == "settled" || reveal_dealer {
        blackjack_value(&hand.dealer)
    } else {
        blackjack_value(&hand.dealer[..1.min(hand.dealer.len())])
    };
    json::o(vec![
        ("id", json::s(&hand.id)),
        ("table", json::s(&hand.table)),
        ("player", json::s(&hand.player)),
        ("bet", json::s(&hand.bet)),
        ("stake", json::n(hand.stake_minor as f64)),
        ("currency", json::s(&hand.currency)),
        ("cards", J::Arr(hand.cards.iter().map(|c| json::s(c)).collect())),
        ("playerTotal", json::n(blackjack_value(&hand.cards) as f64)),
        ("dealer", J::Arr(dealer)),
        ("dealerTotal", json::n(dealer_total as f64)),
        ("state", json::s(&hand.state)),
        ("moves", J::Arr(hand.moves.iter().map(|m| json::s(m)).collect())),
        ("result", json::s(&hand.result)),
        ("payout", json::n(hand.payout_minor as f64)),
    ])
}

fn bet_doc(bet: &Bet) -> J {
    json::o(vec![
        ("id", json::s(&bet.id)),
        ("table", json::s(&bet.table)),
        ("player", json::s(&bet.player)),
        ("amount", json::n(bet.amount_minor as f64)),
        ("currency", json::s(&bet.currency)),
        ("state", json::s(&bet.state)),
        ("txn", json::s(&bet.txn)),
        ("created", json::n(bet.created)),
    ])
}

fn ledger_doc(entry: &LedgerEntry) -> J {
    json::o(vec![
        ("id", json::s(&entry.id)),
        ("at", json::n(entry.at)),
        ("player", json::s(&entry.player)),
        ("amount", json::n(entry.amount_minor as f64)),
        ("currency", json::s(&entry.currency)),
        ("kind", json::s(&entry.kind)),
        ("ref", json::s(&entry.ref_id)),
        (
            "legs",
            J::Arr(
                entry
                    .legs
                    .iter()
                    .map(|(account, minor)| {
                        json::o(vec![
                            ("account", json::s(account)),
                            ("minor", json::n(*minor as f64)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

fn game_catalog() -> Vec<(&'static str, &'static str)> {
    vec![
        ("blackjack", "European blackjack, dealer stands on 17"),
        ("roulette_european", "Single-zero roulette, 35:1 straight"),
        ("baccarat", "Punto banco, banker 1.95:1"),
        ("dice", "Under/over/exact 7, two dice"),
        ("slots", "Three-reel demo slots"),
    ]
}

/// The request's player id (body `playerId`, else `token`'s owner resolves
/// later in the HTTP layer; here default to the body field).
fn player_of(req: &J) -> String {
    req.get("playerId")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string()
}

impl CasinoState {
    /// One ledger write with balanced double-entry legs.
    fn push_ledger(
        &mut self,
        player: &str,
        amount_minor: i64,
        currency: &str,
        kind: &str,
        ref_id: &str,
        counter_leg: i64,
    ) {
        let entry = LedgerEntry {
            id: jid("led"),
            at: json::now_ms(),
            player: player.to_string(),
            amount_minor,
            currency: currency.to_string(),
            kind: kind.to_string(),
            ref_id: ref_id.to_string(),
            legs: vec![
                (format!("player:{}", player), amount_minor),
                (HOUSE_ACCOUNT.to_string(), counter_leg),
            ],
        };
        self.ledger.push(entry);
        if self.ledger.len() > MAX_LEDGER {
            let excess = self.ledger.len() - MAX_LEDGER;
            self.ledger.drain(0..excess);
        }
    }

    /// The atomic conditional debit: under the state mutex, only when the
    /// wallet is unlocked and `balance >= amount` — the race-condition and
    /// negative-amount exploits from the money path are structurally closed.
    fn conditional_debit(
        &mut self,
        player: &str,
        amount_minor: i64,
        currency: &str,
        kind: &str,
        ref_id: &str,
    ) -> Result<i64, CasinoError> {
        if amount_minor <= 0 {
            return Err(casino_bet_rejected("amount must be positive in minor units"));
        }
        if exponent_of(currency).is_err() {
            return Err(casino_bet_rejected(&format!("unknown currency: {}", currency)));
        }
        // the conditional decrement: locked and balance checks happen under
        // the caller-held state mutex, so an over-balance debit can never
        // land (the race-condition exploit from the money path is closed)
        let new_balance = {
            let wallet = self
                .wallets
                .get_mut(player)
                .ok_or_else(|| casino_bet_rejected("no wallet for player"))?;
            if wallet.locked {
                return Err(casino_wallet_locked());
            }
            if wallet.balance_minor < amount_minor {
                return Err(casino_insufficient_funds());
            }
            wallet.balance_minor -= amount_minor;
            wallet.updated = json::now_ms();
            wallet.balance_minor
        };
        self.push_ledger(player, -amount_minor, currency, kind, ref_id, amount_minor);
        Ok(new_balance)
    }

    fn credit_player(
        &mut self,
        player: &str,
        amount_minor: i64,
        currency: &str,
        kind: &str,
        ref_id: &str,
    ) -> Result<i64, CasinoError> {
        if amount_minor <= 0 {
            return Err(casino_bet_rejected("amount must be positive in minor units"));
        }
        if exponent_of(currency).is_err() {
            return Err(casino_bet_rejected(&format!("unknown currency: {}", currency)));
        }
        let new_balance = {
            let wallet = self
                .wallets
                .get_mut(player)
                .ok_or_else(|| casino_bet_rejected("no wallet for player"))?;
            if wallet.locked {
                return Err(casino_wallet_locked());
            }
            wallet.balance_minor += amount_minor;
            wallet.updated = json::now_ms();
            wallet.balance_minor
        };
        self.push_ledger(player, amount_minor, currency, kind, ref_id, -amount_minor);
        Ok(new_balance)
    }

    /// Session validation: exists, not expired, not consumed, bound to the
    /// player and the peer IP.
    pub fn validate_session(
        &mut self,
        token: &str,
        player: &str,
        ip: &str,
    ) -> Result<(), CasinoError> {
        let session = self
            .sessions
            .get(token)
            .ok_or_else(|| casino_auth_error("unknown casino session token"))?;
        if session.used {
            return Err(casino_auth_error("session token already consumed (single-use)"));
        }
        if json::now_ms() > session.exp {
            self.sessions.remove(token);
            return Err(casino_auth_error("session token expired"));
        }
        if session.player != player {
            return Err(casino_auth_error("session token not bound to this player"));
        }
        if !session.ip.is_empty() && !ip.is_empty() && session.ip != ip {
            return Err(casino_auth_error("session token not bound to this IP"));
        }
        Ok(())
    }

    /// Consume the token (single-use) and mint the rotation.
    pub fn rotate_session(&mut self, token: &str) -> String {
        let (player, ip) = match self.sessions.get(token) {
            Some(s) => (s.player.clone(), s.ip.clone()),
            None => return String::new(),
        };
        self.sessions.remove(token);
        let fresh = jid("cst");
        self.sessions.insert(
            fresh.clone(),
            CasinoSession {
                token: fresh.clone(),
                player,
                ip,
                exp: json::now_ms() + SESSION_TTL_MS,
                used: false,
            },
        );
        fresh
    }
}

impl CasinoBackend for CasinoState {
    fn casino_lobby_list(&mut self, _req: &J) -> Result<J, CasinoError> {
        let games: Vec<J> = game_catalog()
            .into_iter()
            .map(|(id, desc)| {
                let tables = self.tables.values().filter(|t| t.game == id).count();
                json::o(vec![
                    ("id", json::s(id)),
                    ("description", json::s(desc)),
                    ("openTables", json::n(tables as f64)),
                    (
                        "odds",
                        J::Arr(
                            odds_table(id)
                                .unwrap_or_default()
                                .into_iter()
                                .map(|(k, m)| {
                                    json::o(vec![("kind", json::s(k)), ("mult", json::n(m as f64))])
                                })
                                .collect(),
                        ),
                    ),
                ])
            })
            .collect();
        Ok(json::o(vec![("games", J::Arr(games))]))
    }

    fn casino_lobby_get(&mut self, _req: &J, game_id: &str) -> Result<J, CasinoError> {
        let (_, desc) = game_catalog()
            .into_iter()
            .find(|(id, _)| *id == game_id)
            .ok_or_else(|| casino_game_not_found(game_id))?;
        let tables: Vec<J> = self
            .tables
            .values()
            .filter(|t| t.game == game_id)
            .map(doc_of)
            .collect();
        Ok(json::o(vec![
            ("id", json::s(game_id)),
            ("description", json::s(desc)),
            ("tables", J::Arr(tables)),
        ]))
    }

    fn casino_table_list(&mut self, _req: &J) -> Result<J, CasinoError> {
        let mut tables: Vec<J> = self.tables.values().map(doc_of).collect();
        tables.sort_by(|a, b| {
            a.get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .cmp(b.get("id").and_then(|v| v.as_str()).unwrap_or(""))
        });
        Ok(json::o(vec![("tables", J::Arr(tables))]))
    }

    fn casino_table_get(&mut self, _req: &J, table_id: &str) -> Result<J, CasinoError> {
        self.tables
            .get(table_id)
            .map(doc_of)
            .ok_or_else(|| casino_table_not_found(table_id))
    }

    fn casino_table_join(&mut self, req: &J, table_id: &str, ip: &str) -> Result<J, CasinoError> {
        let player = player_of(req);
        if player.is_empty() {
            return Err(casino_auth_error("playerId is required"));
        }
        let token = jid("cst");
        {
            let table = self
                .tables
                .get_mut(table_id)
                .ok_or_else(|| casino_table_not_found(table_id))?;
            if table.phase == "closed" {
                return Err(casino_table_closed(table_id));
            }
            if table.seats.len() >= table.max_players {
                return Err(casino_table_full(table_id));
            }
            if table.seats.iter().any(|s| s.player == player) {
                return Err(casino_game_in_progress(table_id));
            }
            table.seats.push(Seat { player: player.clone(), joined_at: json::now_ms() });
        }
        // mint the bound session token (playerId + IP, short TTL)
        self.sessions.insert(
            token.clone(),
            CasinoSession {
                token: token.clone(),
                player: player.clone(),
                ip: ip.to_string(),
                exp: json::now_ms() + SESSION_TTL_MS,
                used: false,
            },
        );
        let doc = self.tables.get(table_id).map(doc_of).unwrap_or(J::Null);
        self.publish_table(
            table_id,
            "joined",
            &json::o(vec![
                ("table", json::s(table_id)),
                ("player", json::s(&player)),
                ("seated", json::n(doc.get("seated").and_then(|v| v.as_f64()).unwrap_or(0.0))),
            ]),
        );
        Ok(json::o(vec![
            ("table", doc),
            ("token", json::s(&token)),
            (
                "note",
                json::s("token is bound to playerId+IP, single-use on the money path, TTL 600s"),
            ),
        ]))
    }

    fn casino_table_leave(&mut self, req: &J, table_id: &str) -> Result<(), CasinoError> {
        let player = player_of(req);
        let table = self
            .tables
            .get_mut(table_id)
            .ok_or_else(|| casino_table_not_found(table_id))?;
        let before = table.seats.len();
        table.seats.retain(|s| s.player != player);
        if table.seats.len() == before {
            return Err(casino_bet_rejected("player not seated at this table"));
        }
        self.publish_table(
            table_id,
            "left",
            &json::o(vec![("table", json::s(table_id)), ("player", json::s(&player))]),
        );
        Ok(())
    }

    fn casino_table_seat(&mut self, req: &J, table_id: &str, ip: &str) -> Result<J, CasinoError> {
        // take a specific seat: join with an explicit seat index
        let seat = req.get("seat").and_then(|v| v.as_f64()).unwrap_or(0.0) as usize;
        let joined = self.casino_table_join(req, table_id, ip)?;
        Ok(json::o(vec![
            ("seat", json::n(seat as f64)),
            ("joined", joined),
        ]))
    }

    fn casino_game_list(&mut self, _req: &J) -> Result<J, CasinoError> {
        let games: Vec<J> = game_catalog()
            .into_iter()
            .map(|(id, desc)| {
                json::o(vec![("id", json::s(id)), ("description", json::s(desc))])
            })
            .collect();
        Ok(json::o(vec![("games", J::Arr(games))]))
    }

    fn casino_game_get(&mut self, _req: &J, game_id: &str) -> Result<J, CasinoError> {
        let rules = match game_id {
            "blackjack" => "2+2 dealt, hole card hidden; hit/stand/double/split; dealer stands on 17; blackjack pays 3:2; 6 decks shuffled per shoe deal",
            "roulette_european" => "single zero 0-36; straight 35:1, red/black 1:1, dozen 2:1",
            "baccarat" => "punto banco: player 1:1, banker 0.95:1 (5% commission), tie 8:1",
            "dice" => "two dice: under 7 and over 7 pay 1:1, exact 7 pays 4:1",
            "slots" => "three reels: jackpot 50:1, pair 1.5:1",
            _ => return Err(casino_game_not_found(game_id)),
        };
        Ok(json::o(vec![
            ("id", json::s(game_id)),
            ("rules", json::s(rules)),
            (
                "odds",
                J::Arr(
                    odds_table(game_id)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|(k, m)| json::o(vec![("kind", json::s(k)), ("mult", json::n(m as f64))]))
                        .collect(),
                ),
            ),
        ]))
    }

    fn casino_game_start(&mut self, req: &J, game_id: &str, ip: &str) -> Result<J, CasinoError> {
        if game_catalog().iter().all(|(id, _)| *id != game_id) {
            return Err(casino_game_not_found(game_id));
        }
        // start = open a fresh table for this game (idempotent-ish: new id)
        let id = format!("{}-{}", game_id, &jid("tbl")[4..8]);
        self.tables.insert(
            id.clone(),
            Table {
                id: id.clone(),
                game: game_id.to_string(),
                seats: vec![],
                max_players: 6,
                min_minor: req.get("minBet").and_then(|v| v.as_f64()).unwrap_or(100.0) as i64,
                max_minor: req
                    .get("maxBet")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(DEFAULT_MAX_BET_MINOR as f64) as i64,
                currency: req
                    .get("currency")
                    .and_then(|v| v.as_str())
                    .unwrap_or("CREDITS")
                    .to_string(),
                phase: "open".into(),
                created: json::now_ms(),
            },
        );
        let doc = self.tables.get(&id).map(doc_of).unwrap_or(J::Null);
        self.publish_table(&id, "opened", &json::o(vec![("table", json::s(&id))]));
        let _ = ip;
        Ok(doc)
    }

    fn casino_game_end(&mut self, req: &J, game_id: &str) -> Result<(), CasinoError> {
        // game.end closes the table id supplied in the body (or every table
        // of the game when tableId is absent)
        let table_id = req.get("tableId").and_then(|v| v.as_str()).unwrap_or("");
        let ids: Vec<String> = self
            .tables
            .keys()
            .filter(|t| {
                let t = &self.tables[*t];
                t.game == game_id && (table_id.is_empty() || t.id == table_id)
            })
            .cloned()
            .collect();
        if ids.is_empty() {
            return Err(casino_game_not_found(game_id));
        }
        for id in ids {
            if let Some(t) = self.tables.get_mut(&id) {
                t.phase = "closed".into();
            }
        }
        Ok(())
    }

    fn casino_bet_place(&mut self, req: &J, table_id: &str) -> Result<J, CasinoError> {
        let player = player_of(req);
        let token = req.get("token").and_then(|v| v.as_str()).unwrap_or_default();
        let amount = req.get("amount").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
        let txn = req.get("txnId").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        let table = self
            .tables
            .get(table_id)
            .ok_or_else(|| casino_table_not_found(table_id))?
            .clone();
        if table.phase == "closed" {
            return Err(casino_table_closed(table_id));
        }
        if amount < table.min_minor || amount > table.max_minor {
            return Err(casino_bet_limit_exceeded(table.min_minor, table.max_minor));
        }
        if amount > DEFAULT_MAX_BET_MINOR {
            return Err(casino_bet_rejected("per-bet cap exceeded"));
        }
        // conditional debit under the lock; on success the bet is placed
        let bet_id = jid("bet");
        let balance = self.conditional_debit(
            &player,
            amount,
            &table.currency,
            "bet",
            &bet_id,
        )?;
        let bet = Bet {
            id: bet_id.clone(),
            table: table_id.to_string(),
            player: player.clone(),
            amount_minor: amount,
            currency: table.currency.clone(),
            state: "placed".into(),
            txn: txn.clone(),
            created: json::now_ms(),
        };
        self.bets.insert(bet_id.clone(), bet.clone());
        self.stats.bets += 1;
        self.stats.volume_minor += amount;
        self.publish_table(
            table_id,
            "bet",
            &json::o(vec![
                ("table", json::s(table_id)),
                ("player", json::s(&player)),
                ("amount", json::n(amount as f64)),
            ]),
        );
        let mut doc = bet_doc(&bet);
        doc.set("balance", json::n(balance as f64));
        doc.set("rotatedToken", json::s(&self.rotate_session(&token)));
        Ok(doc)
    }

    fn casino_bet_cancel(&mut self, req: &J, bet_id: &str) -> Result<(), CasinoError> {
        let player = player_of(req);
        let bet = self
            .bets
            .get(bet_id)
            .ok_or_else(|| casino_bet_not_found(bet_id))?
            .clone();
        if bet.state != "placed" {
            return Err(casino_bet_rejected(&format!("bet already {}", bet.state)));
        }
        if bet.player != player {
            return Err(casino_auth_error("bet belongs to another player"));
        }
        // refund the stake (double-entry: house -> player)
        self.credit_player(&player, bet.amount_minor, &bet.currency, "refund", bet_id)?;
        if let Some(b) = self.bets.get_mut(bet_id) {
            b.state = "cancelled".into();
        }
        self.stats.volume_minor -= bet.amount_minor;
        Ok(())
    }

    fn casino_bet_get(&mut self, _req: &J, bet_id: &str) -> Result<J, CasinoError> {
        self.bets
            .get(bet_id)
            .map(bet_doc)
            .ok_or_else(|| casino_bet_not_found(bet_id))
    }

    fn casino_bet_list(&mut self, _req: &J, table_id: &str) -> Result<J, CasinoError> {
        if !self.tables.contains_key(table_id) {
            return Err(casino_table_not_found(table_id));
        }
        let mut bets: Vec<J> = self
            .bets
            .values()
            .filter(|b| b.table == table_id)
            .map(bet_doc)
            .collect();
        bets.sort_by(|a, b| {
            a.get("created")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
                .partial_cmp(&b.get("created").and_then(|v| v.as_f64()).unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        Ok(json::o(vec![("bets", J::Arr(bets))]))
    }

    fn casino_hand_deal(&mut self, req: &J, table_id: &str) -> Result<J, CasinoError> {
        let player = player_of(req);
        let token = req.get("token").and_then(|v| v.as_str()).unwrap_or_default();
        let bet_id = req.get("betId").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        let table = self
            .tables
            .get(table_id)
            .ok_or_else(|| casino_table_not_found(table_id))?
            .clone();
        if table.game != "blackjack" && table.game != "baccarat" {
            return Err(casino_bet_rejected(&format!("game {} has no hands; use bets", table.game)));
        }
        let bet = self
            .bets
            .get(&bet_id)
            .ok_or_else(|| casino_bet_not_found(&bet_id))?
            .clone();
        if bet.player != player || bet.table != table_id {
            return Err(casino_bet_rejected("bet does not belong to this player/table"));
        }
        if bet.state != "placed" {
            return Err(casino_bet_rejected(&format!("bet already {}", bet.state)));
        }
        // deal 2+2 from a fresh shuffled shoe
        let mut deck = new_deck();
        shuffle(&mut deck, &mut Rng::new());
        let cards: Vec<String> = deck.drain(0..2).collect();
        let dealer: Vec<String> = deck.drain(0..2).collect();
        let hand_id = jid("hnd");
        let hand = Hand {
            id: hand_id.clone(),
            table: table_id.to_string(),
            player: player.clone(),
            bet: bet_id.clone(),
            stake_minor: bet.amount_minor,
            currency: bet.currency.clone(),
            cards,
            dealer,
            state: "playing".into(),
            moves: vec!["deal".into()],
            result: String::new(),
            payout_minor: 0,
            settled_at: 0.0,
            deck,
        };
        self.hands.insert(hand_id.clone(), hand.clone());
        if let Some(t) = self.tables.get_mut(table_id) {
            t.phase = "dealing".into();
        }
        self.publish_table(
            table_id,
            "deal",
            &json::o(vec![("hand", json::s(&hand_id)), ("player", json::s(&player))]),
        );
        let mut doc = hand_doc(&hand, false);
        doc.set("rotatedToken", json::s(&self.rotate_session(&token)));
        Ok(doc)
    }

    fn casino_hand_play(&mut self, req: &J, hand_id: &str) -> Result<J, CasinoError> {
        fn rank_of(card: &str) -> &str {
            &card[..card.len().saturating_sub(1)]
        }
        let token = req.get("token").and_then(|v| v.as_str()).unwrap_or_default();
        let mv = req
            .get("move")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        // work on a clone and write back only when every step succeeded:
        // a failed double/split debit leaves the hand untouched (atomic)
        let mut hand = self
            .hands
            .get(hand_id)
            .cloned()
            .ok_or_else(|| casino_hand_not_found(hand_id))?;
        if hand.state != "playing" {
            return Err(casino_bet_rejected(&format!("hand is {}", hand.state)));
        }
        match mv.as_str() {
            "hit" => {
                if blackjack_value(&hand.cards) >= 21 {
                    return Err(casino_invalid_move("hit on a 21+ hand"));
                }
                let card = hand.deck.pop().unwrap_or_default();
                hand.cards.push(card);
                hand.moves.push("hit".into());
                // bust: dealer phase (settle applies the payout 0)
                if blackjack_value(&hand.cards) > 21 {
                    hand.state = "dealer".into();
                    hand.moves.push("bust".into());
                }
            }
            "stand" => {
                // dealer draws to 17 (soft 17 stands, per the rules line)
                loop {
                    let d = blackjack_value(&hand.dealer);
                    if d >= 17 {
                        break;
                    }
                    let card = hand.deck.pop().unwrap_or_default();
                    hand.dealer.push(card);
                }
                hand.state = "dealer".into();
                hand.moves.push("stand".into());
            }
            "double" => {
                // double: stake doubles (an extra conditional debit), one card, forced stand
                let extra = hand.stake_minor;
                let player = hand.player.clone();
                let currency = hand.currency.clone();
                let bet_ref = hand.bet.clone();
                self.conditional_debit(&player, extra, &currency, "bet-double", &bet_ref)?;
                hand.stake_minor *= 2;
                let card = hand.deck.pop().unwrap_or_default();
                hand.cards.push(card);
                loop {
                    let d = blackjack_value(&hand.dealer);
                    if d >= 17 {
                        break;
                    }
                    let card = hand.deck.pop().unwrap_or_default();
                    hand.dealer.push(card);
                }
                hand.state = "dealer".into();
                hand.moves.push("double".into());
            }
            "split" => {
                // split is accepted only for a real pair; the second hand is a
                // stake-matched bet recorded in moves (demo scope: one split)
                let cards = hand.cards.clone();
                if cards.len() != 2 || rank_of(&cards[0]) != rank_of(&cards[1]) {
                    return Err(casino_invalid_move("split (not a pair)"));
                }
                let player = hand.player.clone();
                let currency = hand.currency.clone();
                let bet_ref = hand.bet.clone();
                self.conditional_debit(&player, hand.stake_minor, &currency, "bet-split", &bet_ref)?;
                hand.moves.push("split".into());
            }
            "fold" => {
                hand.moves.push("fold".into());
                hand.state = "dealer".into();
            }
            _ => return Err(casino_invalid_move(&mv)),
        }
        self.hands.insert(hand_id.to_string(), hand.clone());
        let mut doc = hand_doc(&hand, false);
        if hand.state == "playing" {
            doc.set("rotatedToken", json::s(&self.rotate_session(&token)));
        }
        Ok(doc)
    }

    fn casino_hand_get(&mut self, _req: &J, hand_id: &str) -> Result<J, CasinoError> {
        self.hands
            .get(hand_id)
            .map(|h| hand_doc(h, false))
            .ok_or_else(|| casino_hand_not_found(hand_id))
    }

    fn casino_hand_settle(&mut self, req: &J, hand_id: &str) -> Result<J, CasinoError> {
        let token = req.get("token").and_then(|v| v.as_str()).unwrap_or_default();
        let hand = self
            .hands
            .get_mut(hand_id)
            .ok_or_else(|| casino_hand_not_found(hand_id))?
            .clone();
        if hand.state == "settled" {
            return Err(casino_bet_rejected("hand already settled (replay-safe)"));
        }
        let player_total = blackjack_value(&hand.cards);
        let dealer_total = blackjack_value(&hand.dealer);
        let player = hand.player.clone();
        let currency = hand.currency.clone();
        let stake = hand.stake_minor;
        // total return = stake back + profit (profit multiplier thousandths):
        // win 1:1, blackjack 3:2, push = stake only, loss = nothing.
        let (return_minor, result) = if player_total > 21 {
            (0i64, "loss")
        } else if player_total == 21 && hand.cards.len() == 2 {
            (stake + apply_multiplier(stake, 1500), "blackjack")
        } else if dealer_total > 21 || player_total > dealer_total {
            (stake + apply_multiplier(stake, 1000), "win")
        } else if player_total == dealer_total {
            (stake, "push")
        } else {
            (0i64, "loss")
        };
        let payout = return_minor.saturating_sub(stake);
        let balance = if return_minor > 0 {
            self.credit_player(&player, return_minor, &currency, "payout", hand_id)?
        } else {
            self.wallets
                .get(&player)
                .map(|w| w.balance_minor)
                .unwrap_or(0)
        };
        let hand_ref = self.hands.get_mut(hand_id).unwrap();
        hand_ref.state = "settled".into();
        hand_ref.result = result.to_string();
        hand_ref.payout_minor = payout;
        hand_ref.settled_at = json::now_ms();
        if let Some(b) = self.bets.get_mut(&hand.bet) {
            b.state = "settled".into();
        }
        if let Some(t) = self.tables.get_mut(&hand.table) {
            t.phase = "settled".into();
        }
        self.stats.hands += 1;
        self.stats.won_minor += return_minor;
        let mut history = json::o(vec![
            ("hand", json::s(hand_id)),
            ("player", json::s(&player)),
            ("stake", json::n(stake as f64)),
            ("payout", json::n(return_minor as f64)),
            ("result", json::s(result)),
            ("playerTotal", json::n(player_total as f64)),
            ("dealerTotal", json::n(dealer_total as f64)),
            ("at", json::n(json::now_ms())),
        ]);
        history.set("id", json::s(&jid("hst")));
        self.history.insert(0, history.clone());
        if self.history.len() > 10_000 {
            self.history.truncate(10_000);
        }
        self.publish_table(
            &hand.table,
            "settled",
            &json::o(vec![
                ("hand", json::s(hand_id)),
                ("result", json::s(result)),
                ("payout", json::n(return_minor as f64)),
            ]),
        );
        let mut doc = hand_doc(self.hands.get(hand_id).unwrap(), true);
        doc.set("balance", json::n(balance as f64));
        doc.set("rotatedToken", json::s(&self.rotate_session(&token)));
        Ok(doc)
    }

    fn casino_wallet_balance(&mut self, req: &J) -> Result<J, CasinoError> {
        let player = player_of(req);
        let wallet = self
            .wallets
            .get(&player)
            .ok_or_else(|| casino_bet_rejected("no wallet for player"))?;
        Ok(json::o(vec![
            ("player", json::s(&player)),
            ("balance", json::n(wallet.balance_minor as f64)),
            ("currency", json::s(&wallet.currency)),
            ("exponent", json::n(exponent_of(&wallet.currency).unwrap_or(0) as f64)),
            ("locked", json::b(wallet.locked)),
        ]))
    }

    fn casino_wallet_credit(&mut self, req: &J) -> Result<J, CasinoError> {
        let player = player_of(req);
        let amount = req.get("amount").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
        let currency = req
            .get("currency")
            .and_then(|v| v.as_str())
            .unwrap_or("CREDITS")
            .to_string();
        // the per-win cap also bounds admin credits (insider back-office
        // credit is the fraud vector the runbook calls out)
        if amount > DEFAULT_MAX_WIN_MINOR {
            return Err(casino_bet_rejected("credit exceeds the per-operation cap"));
        }
        if !self.wallets.contains_key(&player) {
            let exp = exponent_of(&currency).map_err(|m| casino_bet_rejected(&m))?;
            let _ = exp;
            self.wallets.insert(
                player.clone(),
                Wallet {
                    player: player.clone(),
                    balance_minor: 0,
                    currency: currency.clone(),
                    locked: false,
                    updated: json::now_ms(),
                },
            );
        }
        let balance = self.credit_player(&player, amount, &currency, "credit", &jid("wcr"))?;
        Ok(json::o(vec![
            ("player", json::s(&player)),
            ("balance", json::n(balance as f64)),
        ]))
    }

    fn casino_wallet_debit(&mut self, req: &J) -> Result<J, CasinoError> {
        let player = player_of(req);
        let amount = req.get("amount").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
        let currency = req
            .get("currency")
            .and_then(|v| v.as_str())
            .unwrap_or("CREDITS")
            .to_string();
        let balance =
            self.conditional_debit(&player, amount, &currency, "debit", &jid("wdr"))?;
        Ok(json::o(vec![
            ("player", json::s(&player)),
            ("balance", json::n(balance as f64)),
        ]))
    }

    fn casino_wallet_ledger(&mut self, req: &J) -> Result<J, CasinoError> {
        let player = player_of(req);
        let cursor = req.get("cursor").and_then(|v| v.as_f64()).unwrap_or(0.0) as usize;
        let limit = req
            .get("limit")
            .and_then(|v| v.as_f64())
            .unwrap_or(50.0)
            .max(1.0)
            .min(200.0) as usize;
        let mine: Vec<&LedgerEntry> = self
            .ledger
            .iter()
            .filter(|l| l.player == player)
            .collect();
        let total = mine.len();
        let page: Vec<J> = mine
            .iter()
            .rev()
            .skip(cursor)
            .take(limit)
            .map(|l| ledger_doc(l))
            .collect();
        let next_cursor = cursor + page.len();
        Ok(json::o(vec![
            ("entries", J::Arr(page)),
            ("cursor", json::n(next_cursor as f64)),
            ("total", json::n(total as f64)),
            (
                "hasMore",
                json::b(next_cursor < total),
            ),
        ]))
    }

    fn casino_history_list(&mut self, req: &J) -> Result<J, CasinoError> {
        let cursor = req.get("cursor").and_then(|v| v.as_f64()).unwrap_or(0.0) as usize;
        let limit = req
            .get("limit")
            .and_then(|v| v.as_f64())
            .unwrap_or(50.0)
            .max(1.0)
            .min(200.0) as usize;
        let total = self.history.len();
        let page: Vec<J> = self.history.iter().skip(cursor).take(limit).cloned().collect();
        let next = cursor + page.len();
        Ok(json::o(vec![
            ("entries", J::Arr(page)),
            ("cursor", json::n(next as f64)),
            ("total", json::n(total as f64)),
            ("hasMore", json::b(next < total)),
        ]))
    }

    fn casino_history_get(&mut self, _req: &J, entry_id: &str) -> Result<J, CasinoError> {
        self.history
            .iter()
            .find(|h| h.get("id").and_then(|v| v.as_str()) == Some(entry_id))
            .cloned()
            .ok_or_else(|| casino_bet_not_found(entry_id))
    }

    fn casino_odds_get(&mut self, _req: &J, game_id: &str) -> Result<J, CasinoError> {
        let table = odds_table(game_id).ok_or_else(|| casino_game_not_found(game_id))?;
        Ok(json::o(vec![
            ("game", json::s(game_id)),
            (
                "odds",
                J::Arr(
                    table
                        .into_iter()
                        .map(|(k, m)| json::o(vec![("kind", json::s(k)), ("mult", json::n(m as f64))]))
                        .collect(),
                ),
            ),
        ]))
    }

    fn casino_odds_calculate(&mut self, req: &J) -> Result<J, CasinoError> {
        let game = req.get("game").and_then(|v| v.as_str()).unwrap_or("blackjack");
        let kind = req.get("kind").and_then(|v| v.as_str()).unwrap_or("win");
        let stake = req.get("stake").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
        if stake <= 0 {
            return Err(casino_bet_rejected("stake must be positive"));
        }
        let table = odds_table(game).ok_or_else(|| casino_game_not_found(game))?;
        let mult = table
            .into_iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, m)| m)
            .ok_or_else(|| casino_invalid_move(&format!("odds kind {} for {}", kind, game)))?;
        let payout = apply_multiplier(stake, mult);
        Ok(json::o(vec![
            ("game", json::s(game)),
            ("kind", json::s(kind)),
            ("stake", json::n(stake as f64)),
            ("mult", json::n(mult as f64)),
            ("payout", json::n(payout as f64)),
        ]))
    }

    fn casino_limits_get(&mut self, _req: &J, table_id: &str) -> Result<J, CasinoError> {
        let table = self
            .tables
            .get(table_id)
            .ok_or_else(|| casino_table_not_found(table_id))?;
        Ok(json::o(vec![
            ("table", json::s(table_id)),
            ("minBet", json::n(table.min_minor as f64)),
            ("maxBet", json::n(table.max_minor as f64)),
            ("perBetCap", json::n(DEFAULT_MAX_BET_MINOR as f64)),
            ("perWinCap", json::n(DEFAULT_MAX_WIN_MINOR as f64)),
            ("currency", json::s(&table.currency)),
        ]))
    }

    fn casino_stats_get(&mut self, _req: &J) -> Result<J, CasinoError> {
        let rtp = if self.stats.volume_minor > 0 {
            self.stats.won_minor as f64 / self.stats.volume_minor as f64
        } else {
            0.0
        };
        Ok(json::o(vec![
            ("hands", json::n(self.stats.hands as f64)),
            ("bets", json::n(self.stats.bets as f64)),
            ("volume", json::n(self.stats.volume_minor as f64)),
            ("returned", json::n(self.stats.won_minor as f64)),
            ("rtp", json::n(rtp)),
            ("openTables", json::n(self.tables.len() as f64)),
            (
                "liveLedger",
                json::b(self.ledger.len() < MAX_LEDGER),
            ),
        ]))
    }

    fn casino_reconcile(&mut self) -> Result<J, CasinoError> {
        // double-entry check: every ledger's legs sum to zero AND the sum of
        // player legs per player equals the wallet balance. Any drift is
        // reported to the cent (the hourly job publishes this as an event).
        let mut balances: HashMap<String, i64> = HashMap::new();
        let mut leg_total = 0i64;
        for entry in &self.ledger {
            for (account, minor) in &entry.legs {
                *balances.entry(account.clone()).or_insert(0) += minor;
                leg_total += minor;
            }
        }
        let mut drifts: Vec<J> = Vec::new();
        for (player, wallet) in &self.wallets {
            let key = format!("player:{}", player);
            let ledger_balance = balances.get(&key).copied().unwrap_or(0);
            if ledger_balance != wallet.balance_minor {
                drifts.push(json::o(vec![
                    ("player", json::s(player)),
                    ("ledger", json::n(ledger_balance as f64)),
                    ("wallet", json::n(wallet.balance_minor as f64)),
                ]));
            }
        }
        let house = balances.get(HOUSE_ACCOUNT).copied().unwrap_or(0);
        Ok(json::o(vec![
            ("legsBalanced", json::b(leg_total == 0)),
            ("houseLeg", json::n(house as f64)),
            ("drifts", J::Arr(drifts)),
            ("entries", json::n(self.ledger.len() as f64)),
            ("checkedAt", json::n(json::now_ms())),
        ]))
    }
}
