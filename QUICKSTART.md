# ⚡ Quick Start (5 Minutes)

## Installation

```bash
# 1. Install tools (if not done)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
sh -c "$(curl -sSfL https://release.solana.com/v1.18.17/install)"
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install latest

# 2. Setup wallet
solana-keygen new --outfile ~/.config/solana/id.json
solana airdrop 2 --url devnet

# 3. Build & demo
npm install
npm run build
npm run demo
```

## What You'll See

The demo shows:
- ✅ Normal swap (low risk) 
- ⚠️ Sandwich detected (high risk)
- 🔐 Transaction routed privately
- 📊 Agent statistics

---

## Deploy to Devnet

```bash
npm run deploy
```

Copy the program ID and update `Anchor.toml`.

---

## For Judges

Just run: `npm run demo`

That's it! 🚀
