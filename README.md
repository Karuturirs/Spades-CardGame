# ♠️ Spades & Judgement Scorekeeper (macOS Desktop App)

A fast, sleek companion application designed for physical card games of **Spades**, **Judgement**, and **Contract Whist**. Built with **Rust WebAssembly (Leptos CSR)**, bundled via **Trunk**, and packaged as a native macOS desktop application using **Tauri v2**.

---

## ✨ Features

### 👥 Player Configuration & Management
- **Flexible Player Count**: Supports **2 to 7 players** with single-click count selector chips.
- **Custom Player Names**: Editable player names with automatic fallback defaults (e.g., "Player 1", "Player 2").
- **Dynamic Adaptability**: Adjusting player counts dynamically adds or trims player entries without losing existing names.

### 🃏 Game Modes & Round Formats
- **Standard 13-Round Ascending Mode**: Starts at 1 card per player in Round 1, scaling up to 13 cards in Round 13 (1 → 13 cards).
- **Extended 25-Round "Pyramid / Mountain" Mode (Reverse Rounds)**:
  - At the completion of Round 13, an interactive decision modal displays the Round 13 leader, full player scorecards, and prompts players whether to wrap up or continue.
  - Choosing to continue seamlessly adds rounds 14 through 25, stepping down from 12 cards back to 1 card (1 → 13 → 1 cards, 25 total rounds).
  - Dynamic score ledger automatically expands from 13 to 25 rows with full history retention.

### 🔀 Automated Dealer / Card Distributor Rotation
- **Cyclic Distribution Engine**: Follows official Judgement rules — **Player 1** deals Round 1, **Player 2** deals Round 2, wrapping cyclically around the player count across all rounds (including reverse rounds).
- **Active Round Dealer Badge**: The current distributor is highlighted directly in the active round header card (`🔀 Distributing: Player X`).
- **Dealer Input Tile Tag**: Highlights the active dealer's input card with a prominent `🔀 Dealer` badge.
- **Permanent Ledger Distributor Column**: An audit column in the score ledger tracks exactly who dealt every completed and upcoming round.

### 🎯 Interactive Round Workflow (Two-Phase Bidding & Trick Tracking)
- **Phase 1: Trick Bidding**:
  - Stepper controls (`+` / `−`) and direct numeric keyboard entry.
  - Bids automatically clamped between `0` and the round's maximum cards.
  - Real-time bid tally displaying total tricks bid vs. total tricks available.
  - Clear Nil indicator (`Guess 0 (Nil: 0 pts)`).
- **Phase 2: Tricks Won & Live Score Preview**:
  - Stepper controls (`+` / `−`) and direct numeric inputs.
  - **Instant Score & Bag Projection**: Dynamic color-coded preview badge on each player's card updates in real time as values change:
    - 🟢 **Exact Match**: `Exact! (+20 pts)` or `Exact! (0 pts)` for Nil.
    - 🟡 **Overtrick**: `+21 pts (🎒+1)` with earned points and bags indicated.
    - 🔴 **Undertrick**: `-29 pts (Undertrick)` showing deficit penalty.
  - **Quick Re-bidding Navigation**: "← Back to Edit Bids" button lets players adjust bids if a misbid is caught before completing the round.

### 🛡️ Smart Validation Engine & Trick Balance Warnings
- **Three-State Trick Balance Validator**:
  - 🟢 **Valid**: `✓ All X tricks accounted for` — Enables round submission.
  - 🟡 **Warning**: `⚠️ X trick(s) remaining (Sum: Y/X)` — Prevents incomplete submissions.
  - 🔴 **Error**: `⛔ Total tricks exceeds X by Y!` — Flags over-allocated tricks.
- **Bound-Guarded Steppers**: Prevents decrementing below `0` or incrementing past the available card count.

### 📋 Full Score Ledger & In-Place Round Editing
- **Round-by-Round Historical Table**: Detailed table listing Round #, Cards dealt, Distributor name, and individual player stats (Bid/Won, Points earned, Bags accumulated).
- **Active Round Highlighting**: Highlights the current round with an animated, pulsing *"In Progress…"* status.
- **Cumulative Totals Row**: Dynamic footer displaying each player's total score, active bags, and bag penalty count.
- **✏️ Retroactive Round Editing Modal**:
  - Click ✏️ on any previous round to open an edit modal.
  - Adjust misheard bids or miscounted tricks for any player.
  - Full sum validation ensures corrected tricks match the round's card count.
  - Automatically recalculates all subsequent rounds, cumulative totals, bags, and penalties.

### 🏆 Real-Time Standings & Victory Podium
- **Live Leaderboard Strip**: Sticky top bar showing players ranked with medals (🥇, 🥈, 🥉), live points, and bag status (`🎒 2/5`) with detailed tooltips.
- **Intelligent Tie-Breaking**: Ranks players by score; ties are resolved by fewest bag penalties, then fewest current bags.
- **Victory Podium (Game Over Screen)**:
  - 3-tier podium celebrating 1st, 2nd, and 3rd place finishers.
  - Comprehensive player stats (Total Score, Tricks Won, Total Bags, Penalties Incurred).
  - Final results table ranking all players.
  - One-click "Start New Game" button.

### 📜 Persistent Game History & In-Progress Match Auto-Save (`localStorage`)
- **Mid-Game Auto-Saving**: Games are continuously auto-saved on every bid, win entry, round submission, or retroactive correction.
- **Refresh & Reload Resilient**: If the browser or app is refreshed or closed mid-game, your in-progress match is instantly restored right where you left off without losing a single trick or bid.
- **Resume Game Banner**: When returning to Setup with an unfinished game, a dedicated banner highlights the active round, players, leader, and allows 1-click continuation or discarding.
- **Last 10 Games Retention**: Stores up to 10 games with timestamp, status (In Progress vs Completed), rounds played, winner/leader, and full standings.
- **Individual Game Deletion**: Delete individual past or in-progress games directly from the history list (`🗑️`), or wipe all history with one click.
- **Dual Screen Access**: View, resume, and manage match history on both the Game Setup screen and the Game Over screen.

### 🖥️ Native macOS Desktop Experience & Modern Dark Aesthetic
- **Tauri v2 Architecture**: High-performance, memory-efficient native macOS desktop shell.
- **100% Offline Standalone Operation**: All WebAssembly, HTML, and CSS assets are bundled directly inside the native app bundle — no localhost server, no external network, and no dependencies needed at runtime.
- **Window Management**: Configured for 1080×780 default resolution (minimum 800×600) with window resizing.
- **Dark Mode UI**: Sleek card-game themed aesthetic with SF Pro typography, glassmorphic cards, smooth button transitions, and suit iconography (♠️).

---

## 🎮 Game Rules & Scoring

Gameplay progresses through rounds where the number of cards dealt corresponds to the round:
- **Round 1**: 1 card per player
- **Round 2**: 2 cards per player
- ...
- **Round 13**: 13 cards per player
- *(Optional Reverse Rounds 14–25: 12 down to 1 card per player)*

### 1. Scoring per Round
| Scenario | Formula | Example |
| :--- | :--- | :--- |
| **Exact Guess (`won == guess`)** | `won × 10` points (0 if guess is 0) | Guess 2, Win 2 ➔ **+20 pts**, 0 bags |
| **Overtrick (`won > guess`)** | `(guess × 10) + (won - guess)` pts<br>+1 bag per overtrick | Guess 2, Win 3 ➔ **+21 pts**, +1 bag<br>Guess 0, Win 1 ➔ **+1 pt**, +1 bag |
| **Undertrick (`won < guess`)** | `-(guess × 10) + won` pts<br>0 bags | Guess 1, Win 0 ➔ **-10 pts**<br>Guess 3, Win 1 ➔ **-29 pts** (`-30 + 1`) |

### 2. Bag Accumulation & 5-Bag Penalty
- Bags accumulate from overtricks across rounds.
- When accumulated bags reach **5**, a **-50 point penalty** is immediately deducted and 5 bags are subtracted.
- Any remaining bags carry over to subsequent rounds (e.g., 6 bags ➔ -50 pts deduction, 1 bag carries forward).

### 3. Card Distribution (Dealing)
- Card distribution rotates clockwise every round starting with Player 1:
  - Round 1: Player 1 distributes
  - Round 2: Player 2 distributes
  - Round `N`: Player `((N - 1) % player_count) + 1` distributes

---

## 🏗️ Architecture & Tech Stack

| Layer | Technology | Role |
| :--- | :--- | :--- |
| **Frontend Framework** | [Leptos 0.7](https://leptos.dev/) (CSR) | Declarative reactive UI in Rust WebAssembly |
| **WASM Bundler** | [Trunk](https://trunkrs.dev/) | Wasm build pipeline, HTML/CSS asset pipeline |
| **Desktop Shell** | [Tauri v2](https://v2.tauri.app/) | Native macOS window host, security, and app packaging |
| **Styling** | Vanilla CSS3 | Modern dark mode desktop UI, glassmorphic design, zero CSS framework overhead |
| **Persistence** | `web-sys` / `localStorage` | Client-side serialization for recent game history |

---

## 🚀 How to Run the App on macOS

### Option 1: Launch the Standalone macOS App (No Server Needed)
Launch the packaged native macOS `.app` bundle:
```bash
open "src-tauri/target/release/bundle/macos/Spades Scorekeeper.app"
```
Or directly execute the compiled binary:
```bash
./src-tauri/target/release/app
```
*(In release mode, all WebAssembly, HTML, and CSS assets are embedded directly into the application, running 100% offline without needing `trunk serve`).*

### Option 2: Live Development Mode
Run the live reload environment:
```bash
npx @tauri-apps/cli dev
```
*(This automatically runs `trunk serve` on `http://127.0.0.1:8080` and opens the native macOS window with hot reload).*

### Option 3: Browser Only (Trunk Wasm)
Run the web application directly in your browser:
```bash
trunk serve
```
Then open [http://127.0.0.1:8080](http://127.0.0.1:8080).

### Option 4: Build Release macOS App Bundle (`.app` / `.dmg`)
```bash
npx @tauri-apps/cli build
```

### Build a DMG with GitHub Actions

The **Build macOS DMG** workflow runs on pushes to `main`, pull requests, version tags, published GitHub Releases, or when started manually from the Actions tab. It builds an unsigned macOS DMG and uploads it as the `spades-scorekeeper-macos-dmg` workflow artifact, retained for 14 days. When a GitHub Release is published, the workflow also attaches the DMG to that release so it remains available on the release page.

The workflow builds for the architecture of GitHub's `macos-latest` runner. Code signing and notarization are not configured.

---

## 🧪 Automated Unit Tests

All scoring equations, nil rules, bag penalty carryovers, dealer rotations, history truncation, and standings ranking are verified with automated unit tests:

```bash
cargo test
```

Test suite coverage includes:
- Exact positive bids & nil bids
- Overtricks from nil and positive bids
- Undertricks and negative scoring
- Bag accumulation, 5-bag penalty deduction, and bag carryover
- Dealer rotation across 2 to 7 players and 25-round progressions
- Standings computation and tie-breaking algorithms
- Game history serialization and 5-game capacity limits
