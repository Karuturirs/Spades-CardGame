# ♠️ Spades & Judgement Scorekeeper (macOS Desktop App)

A companion application designed for physical card games of **Spades** / **Judgement** / **Contract Whist**, built with **Rust WebAssembly (Leptos)**, bundled via **Trunk**, and packaged as a native macOS desktop application using **Tauri v2**.

---

## 🎮 Game Rules & Scoring

The app tracks gameplay across **13 rounds**, starting with 1 card per player in Round 1 up to 13 cards in Round 13.

### 1. Scoring per Round
| Scenario | Formula | Example |
| :--- | :--- | :--- |
| **Exact Guess (`won == guess`)** | `won × 10` points (0 if guess is 0) | Guess 2, Win 2 ➔ **+20 pts**, 0 bags |
| **Overtrick (`won > guess`)** | `(guess × 10) + (won - guess)` pts<br>+1 bag per overtrick | Guess 2, Win 3 ➔ **+21 pts**, +1 bag<br>Guess 0, Win 1 ➔ **+1 pt**, +1 bag |
| **Undertrick (`won < guess`)** | `-(guess × 10) + won` pts<br>0 bags | Guess 1, Win 0 ➔ **-10 pts**<br>Guess 3, Win 1 ➔ **-29 pts** (`-30 + 1`) |

### 2. Bag Accumulation & 5-Bag Penalty
- Bags accumulate from overtricks across rounds.
- When accumulated bags reach **5**, a **-50 point penalty** is immediately deducted and 5 bags are subtracted (any remaining bags carry over, e.g. 6 bags ➔ -50 pts, 1 bag remaining).

---

## ✨ Features

- **Player Setup**: Supports 2 to 7 players with customizable names.
- **Round Bidding**: Steppers and inputs to set predicted tricks, with round sum feedback.
- **Tricks Won Entry with Live Preview**: Real-time score projection (+21 pts, 🎒+1, or undertrick penalty) before submitting.
- **Tricks Sum Validation**: Ensures the total tricks won across all players matches the cards dealt in that round before finalizing.
- **Full 13-Round Score Ledger**: Historical table with color-coded outcome badges (exact, over, under, bag penalty).
- **Edit Past Rounds**: Click ✏️ on any previous round to adjust misheard bids or miscounted tricks.
- **Leaderboard & Standings**: Real-time rankings, bag trackers (`🎒 2/5`), and tie-breaking.
- **Victory Podium**: Celebrates 1st, 2nd, and 3rd place with final breakdown.

---

## 🚀 How to Run the App on macOS

### Option 1: Launch the Standalone macOS App (No Server Needed)
You can launch the packaged native macOS `.app` bundle:
```bash
open "src-tauri/target/release/bundle/macos/Spades Scorekeeper.app"
```
Or directly run the compiled binary:
```bash
./src-tauri/target/release/app
```
*(In release mode, all WebAssembly, HTML, and CSS assets are embedded directly into the application, so it operates 100% offline without needing `trunk serve`)*

### Option 2: Live Development Mode
Run the live reload environment:
```bash
npx @tauri-apps/cli dev
```
*(This automatically runs `trunk serve` on `http://127.0.0.1:8080` and opens the native macOS window).*

### Option 3: Browser Only (Trunk Wasm)
You can also run the web app directly in your browser:
```bash
trunk serve
```
Then open [http://127.0.0.1:8080](http://127.0.0.1:8080).

### Option 4: Build Release macOS App Bundle (`.app` / `.dmg`)
```bash
npx @tauri-apps/cli build
```

---

## 🧪 Running Unit Tests
All scoring equations, nil rules, and 5-bag penalty carryovers are verified with automated unit tests:
```bash
cargo test
```
