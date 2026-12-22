//! Generated roster for Passwords & Cracking (CAT 20 — 20 tools, prefix `pw-`).

pub static TOOLS: &[(&str, &str, &str)] = &[
    ("pw-hashid", "hash/encoding identification: 300+ formats with confidence", "hashid + hash-identifier, expanded"),
    ("pw-crack-fast", "fast-hash cracker: MD5/SHA/NTLM families with rules", "hashcat (fast modes), Rust SIMD"),
    ("pw-crack-slow", "slow-hash cracker: bcrypt/scrypt/PBKDF2/Argon2 with budget governor", "hashcat/john (slow modes), Rust"),
    ("pw-crack-gpu", "GPU compute backend via wgpu (Vulkan/Metal/DX — pure Rust stack)", "hashcat GPU (capability class), wgpu"),
    ("pw-wifi-crack", "WPA handshake/PMKID cracking (from wf-* captures)", "hashcat 22000-mode + aircrack, Rust"),
    ("pw-archive-crack", "archive/document password recovery: ZIP/RAR/7z/PDF/Office", "john jumbo formats, Rust"),
    ("pw-keystore-crack", "keystore cracking: JKS/PKCS12/SSH keys/KDBX", "john keystore formats, Rust"),
    ("pw-krb-crack", "Kerberos ticket cracking: RC4/AES etypes from ad-* roasts", "hashcat krb5 modes, Rust"),
    ("pw-wordlist-forge", "targeted wordlist generation: org names, locales, patterns, leaked-combo reuse", "CeWL + crunch + manual curation"),
    ("pw-rule-forge", "rule synthesis: learn mutation rules from cracked sets", "PACK + manual rulecraft"),
    ("pw-mask-analyze", "password-pattern analysis: masks, length/entropy distributions from cracked corpora", "PACK stats"),
    ("pw-combo-clean", "combolist processing: dedup, normalize, source-tag (engagement-lawful lists)", "manual + unix text tools"),
    ("pw-passphrase-gen", "passphrase/wordlist generators for audits: diceware-style, keyboard walks", "manual + mentalist-class"),
    ("pw-markov-train", "markov-chain model training on corpora for candidate generation", "hashcat markov + OMEN-class"),
    ("pw-spray", "password spraying: many users × few passwords, lockout-aware", "kerbrute + netexec + manual"),
    ("pw-brute-http", "HTTP form/API brute force with WAF-awareness", "hydra http-form + ffuf (auth mode)"),
    ("pw-brute-proto", "protocol brute: SSH/FTP/SMB/RDP/VNC/Telnet with pacing", "hydra/medusa/ncrack, Rust engines"),
    ("pw-brute-db", "database-login testing (pairs with db-sqlbrute)", "hydra db modules"),
    ("pw-default-try", "default-credential validation against discovered services (feeds ns-defaultcreds depth)", "changeme + nuclei defaults"),
    ("pw-credstuff-sim", "credential-stuffing simulation: breach-combos vs own login (authorized measurement)", "manual + badtouch-class, Rust"),
];
