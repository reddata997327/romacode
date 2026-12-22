//! The `casino.*` API group — core domain: money with currency exponents,
//! the error constructors, the double-entry ledger, the deck/RNG, and the
//! `CasinoBackend` trait (the regenerated backend contract: thirty
//! snake_case methods). The HTTP handlers live in `casino_http.rs`; the
//! trait implementation (the in-memory backend with the hardening controls:
//! idempotency via txnId, atomic conditional decrements, per-bet/per-win
//! caps, bound single-use session tokens, settlement-aware rollbacks) lives
//! in `casino_backend.rs`.

#![allow(dead_code)]

use crate::httpd::Response;
use crate::json::{self, J};

// ---------------------------------------------------------------- money

/// The currency exponent table: minor units per currency (amounts cross the
/// wire as integer minor units; the exponent decides the display scale).
pub const CURRENCY_EXPONENTS: [(&str, u8); 10] = [
    ("USD", 2),
    ("EUR", 2),
    ("GBP", 2),
    ("JPY", 0),
    ("POINTS", 0),
    ("CREDITS", 0),
    ("CHIPS", 0),
    ("BTC", 8),
    ("ETH", 8),
    ("SOL", 6),
];

pub fn exponent_of(currency: &str) -> Result<u8, String> {
    CURRENCY_EXPONENTS
        .iter()
        .find(|(c, _)| c.eq_ignore_ascii_case(currency))
        .map(|(_, e)| *e)
        .ok_or_else(|| format!("unknown currency: {}", currency))
}

/// Round a payout in minor units: `amount * mult / 1000`, floor (the
/// payout multipliers are stored in thousandths: 2000 = 2.0x, 2500 = 2.5x).
pub fn apply_multiplier(amount_minor: i64, mult_thousandths: i64) -> i64 {
    (amount_minor * mult_thousandths) / 1000
}

// ---------------------------------------------------------------- errors

/// A casino-domain error with its wire status and `_tag`.
#[derive(Debug, Clone)]
pub struct CasinoError {
    pub status: u16,
    pub tag: &'static str,
    pub message: String,
}

impl CasinoError {
    pub fn to_response(&self) -> Response {
        Response::json(
            self.status,
            json::to_string(&json::o(vec![
                ("_tag", json::s(self.tag)),
                ("message", json::s(&self.message)),
            ])),
        )
    }
    pub fn to_json(&self) -> J {
        json::o(vec![
            ("_tag", json::s(self.tag)),
            ("message", json::s(&self.message)),
        ])
    }
}

fn e(status: u16, tag: &'static str, message: String) -> CasinoError {
    CasinoError { status, tag, message }
}

pub fn casino_table_not_found(id: &str) -> CasinoError {
    e(404, "CasinoTableNotFoundError", format!("Casino table not found: {}", id))
}
pub fn casino_game_not_found(id: &str) -> CasinoError {
    e(404, "CasinoGameNotFoundError", format!("Casino game not found: {}", id))
}
pub fn casino_hand_not_found(id: &str) -> CasinoError {
    e(404, "CasinoHandNotFoundError", format!("Casino hand not found: {}", id))
}
pub fn casino_bet_not_found(id: &str) -> CasinoError {
    e(404, "CasinoBetNotFoundError", format!("Casino bet not found: {}", id))
}
pub fn casino_insufficient_funds() -> CasinoError {
    e(409, "CasinoInsufficientFundsError", "Insufficient funds".into())
}
pub fn casino_bet_rejected(reason: &str) -> CasinoError {
    e(422, "CasinoBetRejectedError", format!("Bet rejected: {}", reason))
}
pub fn casino_invalid_move(mv: &str) -> CasinoError {
    e(422, "CasinoInvalidMoveError", format!("Invalid move: {}", mv))
}
pub fn casino_table_full(id: &str) -> CasinoError {
    e(409, "CasinoTableFullError", format!("Casino table is full: {}", id))
}
pub fn casino_table_closed(id: &str) -> CasinoError {
    e(409, "CasinoTableClosedError", format!("Casino table is closed: {}", id))
}
pub fn casino_bet_limit_exceeded(min: i64, max: i64) -> CasinoError {
    e(
        422,
        "CasinoBetLimitExceededError",
        format!("Bet out of limits ({}–{})", min, max),
    )
}
pub fn casino_game_in_progress(id: &str) -> CasinoError {
    e(
        409,
        "CasinoGameInProgressError",
        format!("Casino game already in progress: {}", id),
    )
}
pub fn casino_wallet_locked() -> CasinoError {
    e(423, "CasinoWalletLockedError", "Wallet is locked".into())
}
pub fn casino_auth_error(msg: &str) -> CasinoError {
    e(401, "CasinoAuthError", msg.to_string())
}
pub fn casino_replay_mismatch() -> CasinoError {
    e(
        409,
        "CasinoIdempotencyConflictError",
        "Idempotency key reused with a different request".into(),
    )
}

// ---------------------------------------------------------------- RNG

/// xorshift64* — deterministic, dependency-free. Seeded from the clock and
/// a process-wide counter (the dealer is not the threat model; the ledger is).
pub struct Rng(pub u64);

static RNG_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Rng {
    pub fn new() -> Rng {
        let seed = (json::now_ms() as u64)
            ^ (RNG_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) << 32)
            ^ (std::process::id() as u64);
        Rng(seed.max(1))
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

pub const RANKS: [&str; 13] = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"];
pub const SUITS: [&str; 4] = ["s", "d", "h", "c"];

pub fn new_deck() -> Vec<String> {
    let mut deck = Vec::with_capacity(52);
    for s in SUITS {
        for r in RANKS {
            deck.push(format!("{}{}", r, s));
        }
    }
    deck
}

pub fn shuffle(deck: &mut Vec<String>, rng: &mut Rng) {
    for i in (1..deck.len()).rev() {
        let j = rng.below(i + 1);
        deck.swap(i, j);
    }
}

/// Blackjack hand value: aces count 11 then degrade to 1.
pub fn blackjack_value(cards: &[String]) -> u32 {
    let mut total = 0u32;
    let mut aces = 0u32;
    for c in cards {
        let rank = &c[..c.len().saturating_sub(1)];
        match rank {
            "A" => {
                aces += 1;
                total += 11;
            }
            "J" | "Q" | "K" | "10" => total += 10,
            r => total += r.parse::<u32>().unwrap_or(0),
        }
    }
    while total > 21 && aces > 0 {
        total -= 10;
        aces -= 1;
    }
    total
}

/// The odds/payout table per game. `mult` is the PROFIT multiplier in
/// thousandths of the stake ("pays X:1" -> profit X*1000); the settle math
/// credits the profit on top of the stake back (a push returns the stake
/// with zero profit, a loss returns nothing).
pub fn odds_table(game: &str) -> Option<Vec<(&'static str, i64)>> {
    match game {
        "blackjack" => Some(vec![
            ("win", 1000),
            ("blackjack", 1500),
            ("push", 0),
            ("loss", 0),
        ]),
        "roulette_european" => Some(vec![
            ("straight_35_1", 35000),
            ("split_17_1", 17000),
            ("red_black_even", 1000),
            ("dozen_2_1", 2000),
        ]),
        "baccarat" => Some(vec![("player", 1000), ("banker", 950), ("tie", 8000)]),
        "dice" => Some(vec![("under_7", 1000), ("over_7", 1000), ("exact_7", 4000)]),
        "slots" => Some(vec![("jackpot", 49000), ("pair", 500), ("none", 0)]),
        _ => None,
    }
}

// ---------------------------------------------------------------- state

pub const HOUSE_ACCOUNT: &str = "house";
/// Session tokens live 10 minutes (short TTL).
pub const SESSION_TTL_MS: f64 = 600_000.0;
/// Rollbacks are accepted only within 60 seconds and only for unsettled hands.
pub const ROLLBACK_WINDOW_MS: f64 = 60_000.0;
/// Default per-bet and per-win caps in minor units (the wallet owner can be
/// a whale elsewhere; here every table enforces its own limits anyway).
pub const DEFAULT_MAX_BET_MINOR: i64 = 100_000_000;
pub const DEFAULT_MAX_WIN_MINOR: i64 = 500_000_000;
/// Scrollback-equivalent for the ledger: hard sanity cap.
pub const MAX_LEDGER: usize = 100_000;

#[derive(Debug, Clone)]
pub struct Seat {
    pub player: String,
    pub joined_at: f64,
}

#[derive(Debug, Clone)]
pub struct Table {
    pub id: String,
    pub game: String,
    pub seats: Vec<Seat>,
    pub max_players: usize,
    pub min_minor: i64,
    pub max_minor: i64,
    pub currency: String,
    pub phase: String, // open | dealing | settled | closed
    pub created: f64,
}

#[derive(Debug, Clone)]
pub struct Wallet {
    pub player: String,
    pub balance_minor: i64,
    pub currency: String,
    pub locked: bool,
    pub updated: f64,
}

#[derive(Debug, Clone)]
pub struct LedgerEntry {
    pub id: String,
    pub at: f64,
    pub player: String,
    pub amount_minor: i64,
    pub currency: String,
    /// credit | debit | bet | payout | refund | rollback
    pub kind: String,
    pub ref_id: String,
    /// double-entry legs: (account, minor delta) — always sums to zero.
    pub legs: Vec<(String, i64)>,
}

#[derive(Debug, Clone)]
pub struct Bet {
    pub id: String,
    pub table: String,
    pub player: String,
    pub amount_minor: i64,
    pub currency: String,
    pub state: String, // placed | cancelled | settled
    pub txn: String,
    pub created: f64,
}

#[derive(Debug, Clone)]
pub struct Hand {
    pub id: String,
    pub table: String,
    pub player: String,
    pub bet: String,
    pub stake_minor: i64,
    pub currency: String,
    pub cards: Vec<String>,
    pub dealer: Vec<String>,
    /// playing | dealer | settled
    pub state: String,
    pub moves: Vec<String>,
    pub result: String,
    pub payout_minor: i64,
    pub settled_at: f64,
    pub deck: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CasinoSession {
    pub token: String,
    pub player: String,
    pub ip: String,
    pub exp: f64,
    /// single-use semantics for the money path: consumed once, rotated.
    pub used: bool,
}

#[derive(Debug, Clone)]
pub struct IdemEntry {
    pub hash: String,
    pub status: u16,
    pub response: J,
}

#[derive(Debug, Default)]
pub struct Stats {
    pub hands: u64,
    pub bets: u64,
    pub volume_minor: i64,
    pub won_minor: i64,
}

#[derive(Debug, Default)]
pub struct CasinoState {
    pub tables: std::collections::HashMap<String, Table>,
    pub hands: std::collections::HashMap<String, Hand>,
    pub bets: std::collections::HashMap<String, Bet>,
    pub wallets: std::collections::HashMap<String, Wallet>,
    pub ledger: Vec<LedgerEntry>,
    pub history: Vec<J>,
    pub sessions: std::collections::HashMap<String, CasinoSession>,
    /// key: `{player}:{txnId}` -> stored hash + cached replay response.
    pub idempotency: std::collections::HashMap<String, IdemEntry>,
    pub nonces: std::collections::HashSet<String>,
    pub stats: Stats,
    /// live SSE watchers per table (casino.table.watch).
    pub watchers: std::collections::HashMap<String, Vec<(String, std::sync::mpsc::Sender<String>)>>,
}

impl CasinoState {
    pub fn new() -> CasinoState {
        CasinoState::default()
    }

    /// Seed the default lobby tables when empty (blackjack / roulette /
    /// dice), so the lobby is live from the first boot.
    pub fn seed_if_empty(&mut self) {
        if !self.tables.is_empty() {
            return;
        }
        for (game, min, max, currency) in [
            ("blackjack", 100, 1_000_000, "CREDITS"),
            ("roulette_european", 100, 5_000_000, "CREDITS"),
            ("dice", 10, 100_000, "CREDITS"),
        ] {
            let id = format!("{}-1", game);
            self.tables.insert(
                id.clone(),
                Table {
                    id,
                    game: game.to_string(),
                    seats: vec![],
                    max_players: 6,
                    min_minor: min,
                    max_minor: max,
                    currency: currency.to_string(),
                    phase: "open".into(),
                    created: json::now_ms(),
                },
            );
        }
    }

    /// The publish channel for table mutations (SSE watch feeds).
    pub fn publish_table(&mut self, table: &str, event: &str, doc: &J) {
        if let Some(list) = self.watchers.get_mut(table) {
            let frame = event_frame(event, doc);
            list.retain(|(_, tx)| tx.send(frame.clone()).is_ok());
        }
    }
}

/// An SSE `data:` frame for a table event.
pub fn event_frame(event: &str, doc: &J) -> String {
    format!(
        "event: casino.table.{}\ndata: {}\n\n",
        event,
        json::to_string(doc)
    )
}

// ---------------------------------------------------------------- trait

/// The regenerated backend contract: thirty snake_case methods, one per
/// `casino.*` operation. `req` is the parsed JSON body; `ip` the caller's
/// peer address (session binding).
pub trait CasinoBackend {
    fn casino_lobby_list(&mut self, req: &J) -> Result<J, CasinoError>;
    fn casino_lobby_get(&mut self, req: &J, game_id: &str) -> Result<J, CasinoError>;
    fn casino_table_list(&mut self, req: &J) -> Result<J, CasinoError>;
    fn casino_table_get(&mut self, req: &J, table_id: &str) -> Result<J, CasinoError>;
    fn casino_table_join(&mut self, req: &J, table_id: &str, ip: &str) -> Result<J, CasinoError>;
    fn casino_table_leave(&mut self, req: &J, table_id: &str) -> Result<(), CasinoError>;
    fn casino_table_seat(&mut self, req: &J, table_id: &str, ip: &str) -> Result<J, CasinoError>;
    fn casino_game_list(&mut self, req: &J) -> Result<J, CasinoError>;
    fn casino_game_get(&mut self, req: &J, game_id: &str) -> Result<J, CasinoError>;
    fn casino_game_start(&mut self, req: &J, game_id: &str, ip: &str) -> Result<J, CasinoError>;
    fn casino_game_end(&mut self, req: &J, game_id: &str) -> Result<(), CasinoError>;
    fn casino_bet_place(&mut self, req: &J, table_id: &str) -> Result<J, CasinoError>;
    fn casino_bet_cancel(&mut self, req: &J, bet_id: &str) -> Result<(), CasinoError>;
    fn casino_bet_get(&mut self, req: &J, bet_id: &str) -> Result<J, CasinoError>;
    fn casino_bet_list(&mut self, req: &J, table_id: &str) -> Result<J, CasinoError>;
    fn casino_hand_deal(&mut self, req: &J, table_id: &str) -> Result<J, CasinoError>;
    fn casino_hand_play(&mut self, req: &J, hand_id: &str) -> Result<J, CasinoError>;
    fn casino_hand_get(&mut self, req: &J, hand_id: &str) -> Result<J, CasinoError>;
    fn casino_hand_settle(&mut self, req: &J, hand_id: &str) -> Result<J, CasinoError>;
    fn casino_wallet_balance(&mut self, req: &J) -> Result<J, CasinoError>;
    fn casino_wallet_credit(&mut self, req: &J) -> Result<J, CasinoError>;
    fn casino_wallet_debit(&mut self, req: &J) -> Result<J, CasinoError>;
    fn casino_wallet_ledger(&mut self, req: &J) -> Result<J, CasinoError>;
    fn casino_history_list(&mut self, req: &J) -> Result<J, CasinoError>;
    fn casino_history_get(&mut self, req: &J, entry_id: &str) -> Result<J, CasinoError>;
    fn casino_odds_get(&mut self, req: &J, game_id: &str) -> Result<J, CasinoError>;
    fn casino_odds_calculate(&mut self, req: &J) -> Result<J, CasinoError>;
    fn casino_limits_get(&mut self, req: &J, table_id: &str) -> Result<J, CasinoError>;
    fn casino_stats_get(&mut self, req: &J) -> Result<J, CasinoError>;
    fn casino_reconcile(&mut self) -> Result<J, CasinoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exponents() {
        assert_eq!(exponent_of("USD").unwrap(), 2);
        assert_eq!(exponent_of("POINTS").unwrap(), 0);
        assert_eq!(exponent_of("BTC").unwrap(), 8);
        assert!(exponent_of("XXX").is_err());
    }

    #[test]
    fn multipliers() {
        assert_eq!(apply_multiplier(1000, 2000), 2000);
        assert_eq!(apply_multiplier(1000, 2500), 2500);
        assert_eq!(apply_multiplier(999, 2500), 2497); // floor
        assert_eq!(apply_multiplier(1000, 0), 0);
    }

    #[test]
    fn blackjack_values() {
        assert_eq!(blackjack_value(&["As".into(), "Ks".into()]), 21);
        assert_eq!(blackjack_value(&["As".into(), "As".into(), "9s".into()]), 21);
        assert_eq!(blackjack_value(&["5s".into(), "9d".into()]), 14);
        assert_eq!(blackjack_value(&["As".into(), "As".into(), "As".into()]), 13);
    }

    #[test]
    fn deck_and_odds() {
        let mut deck = new_deck();
        assert_eq!(deck.len(), 52);
        let mut rng = Rng::new();
        shuffle(&mut deck, &mut rng);
        assert_eq!(deck.len(), 52);
        assert!(odds_table("blackjack").is_some());
        assert!(odds_table("unknown").is_none());
    }

    #[test]
    fn error_shapes() {
        let err = casino_bet_limit_exceeded(100, 1000);
        assert_eq!(err.status, 422);
        assert_eq!(err.tag, "CasinoBetLimitExceededError");
        assert_eq!(err.message, "Bet out of limits (100–1000)");
        let doc = err.to_json();
        assert_eq!(doc.get("message").and_then(|v| v.as_str()), Some("Bet out of limits (100–1000)"));
    }
}
