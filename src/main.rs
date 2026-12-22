mod game;

use game::*;
use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppPhase {
    Setup,
    Bidding,
    EnteringWins,
    GameOver,
}

#[component]
pub fn App() -> impl IntoView {
    // Game configuration state
    let (num_players, set_num_players) = signal(4usize);
    let (player_names, set_player_names) = signal(vec![
        "Player 1".to_string(),
        "Player 2".to_string(),
        "Player 3".to_string(),
        "Player 4".to_string(),
    ]);

    // Active game state
    let (phase, set_phase) = signal(AppPhase::Setup);
    let (players, set_players) = signal(Vec::<Player>::new());
    let (current_round, set_current_round) = signal(1usize); // 1 to 13
    let (completed_rounds, set_completed_rounds) = signal(Vec::<RoundRecord>::new());

    // Current round input buffers
    let (current_bids, set_current_bids) = signal(Vec::<i32>::new());
    let (current_wins, set_current_wins) = signal(Vec::<i32>::new());

    // Modal or editing state for previous round
    let (editing_round, set_editing_round) = signal(Option::<usize>::None);

    // Synchronize player name fields when num_players changes in Setup
    let update_player_count = move |count: usize| {
        let count = count.clamp(2, 7);
        set_num_players.set(count);
        set_player_names.update(|names| {
            if names.len() < count {
                for i in (names.len() + 1)..=count {
                    names.push(format!("Player {}", i));
                }
            } else if names.len() > count {
                names.truncate(count);
            }
        });
    };

    // Start a new game with configured players
    let start_game = move |_| {
        let names = player_names.get();
        let new_players: Vec<Player> = names
            .into_iter()
            .enumerate()
            .map(|(i, name)| {
                let trimmed = name.trim().to_string();
                Player {
                    id: i,
                    name: if trimmed.is_empty() {
                        format!("Player {}", i + 1)
                    } else {
                        trimmed
                    },
                }
            })
            .collect();

        let p_count = new_players.len();
        set_players.set(new_players);
        set_completed_rounds.set(Vec::new());
        set_current_round.set(1);
        set_current_bids.set(vec![0; p_count]);
        set_current_wins.set(vec![0; p_count]);
        set_editing_round.set(None);
        set_phase.set(AppPhase::Bidding);
    };

    // Reset back to setup screen
    let reset_game = move |_| {
        set_phase.set(AppPhase::Setup);
        set_completed_rounds.set(Vec::new());
        set_current_round.set(1);
        set_editing_round.set(None);
    };

    // Lock bids and move to EnteringWins
    let lock_bids = move |_| {
        let p_count = players.get().len();
        set_current_wins.set(vec![0; p_count]);
        set_phase.set(AppPhase::EnteringWins);
    };

    // Back from wins to bids
    let back_to_bids = move |_| {
        set_phase.set(AppPhase::Bidding);
    };

    // Submit tricks won for current round
    let submit_round = move |_| {
        let r_num = current_round.get();
        let cards = r_num;
        let bids = current_bids.get();
        let wins = current_wins.get();
        let p_list = players.get();

        let round_data: Vec<PlayerRoundData> = p_list
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let guess = bids.get(i).copied().unwrap_or(0);
                let won = wins.get(i).copied().unwrap_or(0);
                let (score_delta, bags_delta) = calculate_round_result(guess, won);
                PlayerRoundData {
                    guess,
                    won,
                    score_delta,
                    bags_delta,
                }
            })
            .collect();

        set_completed_rounds.update(|records| {
            records.push(RoundRecord {
                round_num: r_num,
                cards,
                player_data: round_data,
            });
        });

        if r_num >= 13 {
            set_phase.set(AppPhase::GameOver);
        } else {
            let next_r = r_num + 1;
            set_current_round.set(next_r);
            set_current_bids.set(vec![0; p_list.len()]);
            set_current_wins.set(vec![0; p_list.len()]);
            set_phase.set(AppPhase::Bidding);
        }
    };

    // Update individual player bid
    let update_bid = move |player_idx: usize, delta: i32| {
        let max_cards = current_round.get() as i32;
        set_current_bids.update(|bids| {
            if let Some(b) = bids.get_mut(player_idx) {
                *b = (*b + delta).clamp(0, max_cards);
            }
        });
    };

    // Set individual player bid directly
    let set_bid_value = move |player_idx: usize, val: i32| {
        let max_cards = current_round.get() as i32;
        set_current_bids.update(|bids| {
            if let Some(b) = bids.get_mut(player_idx) {
                *b = val.clamp(0, max_cards);
            }
        });
    };

    // Update individual player tricks won
    let update_win = move |player_idx: usize, delta: i32| {
        let max_cards = current_round.get() as i32;
        set_current_wins.update(|wins| {
            if let Some(w) = wins.get_mut(player_idx) {
                *w = (*w + delta).clamp(0, max_cards);
            }
        });
    };

    // Set individual player tricks won directly
    let set_win_value = move |player_idx: usize, val: i32| {
        let max_cards = current_round.get() as i32;
        set_current_wins.update(|wins| {
            if let Some(w) = wins.get_mut(player_idx) {
                *w = val.clamp(0, max_cards);
            }
        });
    };

    // Reopen a previous round for correction
    let edit_completed_round = move |r_idx: usize| {
        set_editing_round.set(Some(r_idx));
    };

    // Save edited round
    let save_edited_round = move |r_idx: usize, updated_data: Vec<PlayerRoundData>| {
        set_completed_rounds.update(|recs| {
            if let Some(rec) = recs.get_mut(r_idx) {
                rec.player_data = updated_data;
            }
        });
        set_editing_round.set(None);
    };

    view! {
        <div class="app-container">
            // Navigation & Header Bar
            <header class="app-header">
                <div class="header-brand">
                    <span class="brand-suit">"♠"</span>
                    <span class="brand-title">"Spades & Judgement"</span>
                    <span class="brand-tag">"Companion"</span>
                </div>
                <div class="header-rules-badge">
                    <span>"13 Rounds (1 → 13 Cards) • 🎒 5 Bags = -50"</span>
                </div>
                {move || {
                    if phase.get() != AppPhase::Setup {
                        view! {
                            <button type="button" class="btn-secondary btn-sm" on:click=reset_game>
                                "↺ New Game"
                            </button>
                        }.into_any()
                    } else {
                        view! { <span /> }.into_any()
                    }
                }}
            </header>

            // Main Content Area
            <main class="app-main">
                {move || match phase.get() {
                    AppPhase::Setup => view! {
                        <SetupView
                            num_players=num_players
                            player_names=player_names
                            set_player_names=set_player_names
                            on_count_change=update_player_count
                            on_start=start_game
                        />
                    }.into_any(),

                    AppPhase::Bidding | AppPhase::EnteringWins => view! {
                        <ActiveGameView
                            phase=phase
                            players=players
                            current_round=current_round
                            completed_rounds=completed_rounds
                            current_bids=current_bids
                            current_wins=current_wins
                            on_update_bid=update_bid
                            on_set_bid=set_bid_value
                            on_update_win=update_win
                            on_set_win=set_win_value
                            on_lock_bids=lock_bids
                            on_back_to_bids=back_to_bids
                            on_submit_round=submit_round
                            editing_round=editing_round
                            on_edit_round=edit_completed_round
                            on_save_edit=save_edited_round
                            on_cancel_edit=move |_| set_editing_round.set(None)
                        />
                    }.into_any(),

                    AppPhase::GameOver => view! {
                        <GameOverView
                            players=players
                            completed_rounds=completed_rounds
                            on_new_game=reset_game
                        />
                    }.into_any(),
                }}
            </main>
        </div>
    }
}

// -------------------------------------------------------------
// SETUP VIEW
// -------------------------------------------------------------
#[component]
fn SetupView<F, G>(
    num_players: ReadSignal<usize>,
    player_names: ReadSignal<Vec<String>>,
    set_player_names: WriteSignal<Vec<String>>,
    on_count_change: F,
    on_start: G,
) -> impl IntoView
where
    F: Fn(usize) + Copy + Send + Sync + 'static,
    G: Fn(leptos::ev::MouseEvent) + Send + Sync + 'static,
{
    view! {
        <div class="setup-card">
            <div class="card-hero">
                <div class="card-icon">"🂡"</div>
                <h2>"Game Setup"</h2>
                <p class="subtitle">
                    "Track bids, tricks won, bags, and penalties across 13 rounds of play."
                </p>
            </div>

            <div class="setup-section">
                <label class="section-label">"Number of Players"</label>
                <div class="player-count-picker">
                    {(2..=7).map(|n| {
                        let is_active = move || num_players.get() == n;
                        view! {
                            <button
                                type="button"
                                class=move || if is_active() { "btn-count active" } else { "btn-count" }
                                on:click=move |_| on_count_change(n)
                            >
                                {n}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>

            <div class="setup-section">
                <label class="section-label">"Player Names"</label>
                <div class="player-inputs-grid">
                    {move || {
                        let names = player_names.get();
                        names.into_iter().enumerate().map(|(idx, name)| {
                            let placeholder = format!("Player {}", idx + 1);
                            view! {
                                <div class="player-input-row">
                                    <span class="player-badge">{format!("#{}", idx + 1)}</span>
                                    <input
                                        type="text"
                                        class="text-input"
                                        placeholder=placeholder
                                        prop:value=name
                                        on:input=move |ev| {
                                            let val = event_target_value(&ev);
                                            set_player_names.update(|list| {
                                                if let Some(item) = list.get_mut(idx) {
                                                    *item = val;
                                                }
                                            });
                                        }
                                    />
                                </div>
                            }
                        }).collect_view()
                    }}
                </div>
            </div>

            <div class="rules-recap-box">
                <h4>"📜 Scoring Rules Summary"</h4>
                <ul>
                    <li>"Exact guess: <strong>10 points</strong> per trick (0 points if guessed 0)."</li>
                    <li>"Overtricks: <strong>+1 point</strong> and <strong>+1 bag</strong> per overtrick."</li>
                    <li>"Undertricks: <strong>-(guess × 10) + won</strong> (e.g. guess 3, win 1 = -29)."</li>
                    <li>"Bag penalty: <strong>-50 points</strong> on reaching every 5 bags."</li>
                </ul>
            </div>

            <button type="button" class="btn-primary btn-large btn-block" on:click=on_start>
                "Start Game (13 Rounds) ➔"
            </button>
        </div>
    }
}

// -------------------------------------------------------------
// ACTIVE GAME VIEW
// -------------------------------------------------------------
#[component]
fn ActiveGameView<B, SB, W, SW, LB, BB, SR, ER, SE, CE>(
    phase: ReadSignal<AppPhase>,
    players: ReadSignal<Vec<Player>>,
    current_round: ReadSignal<usize>,
    completed_rounds: ReadSignal<Vec<RoundRecord>>,
    current_bids: ReadSignal<Vec<i32>>,
    current_wins: ReadSignal<Vec<i32>>,
    on_update_bid: B,
    on_set_bid: SB,
    on_update_win: W,
    on_set_win: SW,
    on_lock_bids: LB,
    on_back_to_bids: BB,
    on_submit_round: SR,
    editing_round: ReadSignal<Option<usize>>,
    on_edit_round: ER,
    on_save_edit: SE,
    on_cancel_edit: CE,
) -> impl IntoView
where
    B: Fn(usize, i32) + Copy + Send + Sync + 'static,
    SB: Fn(usize, i32) + Copy + Send + Sync + 'static,
    W: Fn(usize, i32) + Copy + Send + Sync + 'static,
    SW: Fn(usize, i32) + Copy + Send + Sync + 'static,
    LB: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
    BB: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
    SR: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
    ER: Fn(usize) + Copy + Send + Sync + 'static,
    SE: Fn(usize, Vec<PlayerRoundData>) + Copy + Send + Sync + 'static,
    CE: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
{
    // Derive standings
    let standings = move || {
        let p = players.get();
        let r = completed_rounds.get();
        compute_all_standings(&p, &r)
    };

    let total_cards = move || current_round.get();

    // Sum of bids in current round
    let sum_bids = move || current_bids.get().iter().sum::<i32>();

    // Sum of wins entered in current round
    let sum_wins = move || current_wins.get().iter().sum::<i32>();

    // Validate wins match round cards
    let wins_valid = move || sum_wins() == total_cards() as i32;

    view! {
        <div class="active-dashboard">
            // Leaderboard / Standings Bar
            <div class="standings-strip">
                <div class="standings-title">"🏆 Standings"</div>
                <div class="standings-cards">
                    {move || {
                        standings().into_iter().map(|s| {
                            let rank_icon = match s.rank {
                                1 => "🥇",
                                2 => "🥈",
                                3 => "🥉",
                                _ => "•",
                            };
                            view! {
                                <div class=format!("player-chip rank-{}", s.rank)>
                                    <span class="chip-rank">{rank_icon}</span>
                                    <span class="chip-name">{s.name}</span>
                                    <span class="chip-score">{format!("{} pts", s.total_score)}</span>
                                    <span class="chip-bags" title=format!("{} total bags, {} penalties", s.total_bags_accumulated, s.bag_penalties_count)>
                                        {format!("🎒 {}/5", s.current_bags)}
                                    </span>
                                </div>
                            }
                        }).collect_view()
                    }}
                </div>
            </div>

            // Active Round Input Card
            <div class="round-control-card">
                <div class="round-header-row">
                    <div class="round-badge">
                        <span class="round-num">{move || format!("Round {}", current_round.get())}</span>
                        <span class="round-cards">{move || format!("🃏 {} Cards dealt each", total_cards())}</span>
                    </div>
                    <div class="phase-indicator">
                        {move || match phase.get() {
                            AppPhase::Bidding => view! {
                                <span class="badge badge-bidding">"🎯 Step 1: Record Guesses"</span>
                            }.into_any(),
                            AppPhase::EnteringWins => view! {
                                <span class="badge badge-wins">"🏆 Step 2: Record Tricks Won"</span>
                            }.into_any(),
                            _ => view! { <span /> }.into_any(),
                        }}
                    </div>
                </div>

                // Phase 1: Bidding
                {move || {
                    if phase.get() == AppPhase::Bidding {
                        let p_list = players.get();
                        let bids = current_bids.get();
                        let cards = total_cards() as i32;

                        view! {
                            <div class="input-phase-content">
                                <p class="phase-instructions">
                                    "Enter how many tricks each player predicts they will win (0 to "
                                    {cards}
                                    "):"
                                </p>
                                <div class="player-controls-grid">
                                    {p_list.into_iter().enumerate().map(|(idx, p)| {
                                        let bid = bids.get(idx).copied().unwrap_or(0);
                                        let is_minus_disabled = bid <= 0;
                                        let is_plus_disabled = bid >= cards;
                                        view! {
                                            <div class="player-control-tile">
                                                <div class="tile-player-name">{p.name}</div>
                                                <div class="stepper-row">
                                                    <button
                                                        type="button"
                                                        class="btn-step"
                                                        disabled=is_minus_disabled
                                                        on:click=move |_| on_update_bid(idx, -1)
                                                    >
                                                        "−"
                                                    </button>
                                                    <input
                                                        type="number"
                                                        class="input-step-value"
                                                        min="0"
                                                        max=cards
                                                        prop:value=bid
                                                        on:input=move |ev| {
                                                            if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                                                                on_set_bid(idx, v);
                                                            }
                                                        }
                                                    />
                                                    <button
                                                        type="button"
                                                        class="btn-step"
                                                        disabled=is_plus_disabled
                                                        on:click=move |_| on_update_bid(idx, 1)
                                                    >
                                                        "+"
                                                    </button>
                                                </div>
                                                <div class="tile-hint">
                                                    {if bid == 0 { "Guess 0 (Nil: 0 pts)" } else { "Predicted tricks" }}
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>

                                <div class="phase-footer-bar">
                                    <div class="bids-summary">
                                        <span>"Total Bids Placed: "</span>
                                        <strong>{sum_bids}</strong>
                                        <span class="subtext">{format!(" (out of {} available tricks)", cards)}</span>
                                    </div>
                                    <button type="button" class="btn-primary btn-large" on:click=on_lock_bids>
                                        "Lock Bids & Play Hand ➔"
                                    </button>
                                </div>
                            </div>
                        }.into_any()
                    } else if phase.get() == AppPhase::EnteringWins {
                        let p_list = players.get();
                        let bids = current_bids.get();
                        let wins = current_wins.get();
                        let cards = total_cards() as i32;

                        view! {
                            <div class="input-phase-content">
                                <p class="phase-instructions">
                                    "Enter actual tricks won by each player in this round:"
                                </p>
                                <div class="player-controls-grid">
                                    {p_list.into_iter().enumerate().map(|(idx, p)| {
                                        let bid = bids.get(idx).copied().unwrap_or(0);
                                        let won = wins.get(idx).copied().unwrap_or(0);
                                        let (score_proj, bags_proj) = calculate_round_result(bid, won);

                                        let result_preview = if won == bid {
                                            if bid == 0 {
                                                "Exact! (0 pts)".to_string()
                                            } else {
                                                format!("Exact! (+{} pts)", score_proj)
                                            }
                                        } else if won > bid {
                                            format!("+{} pts (🎒+{})", score_proj, bags_proj)
                                        } else {
                                            format!("{} pts (Undertrick)", score_proj)
                                        };

                                        let preview_class = if won == bid {
                                            "preview-exact"
                                        } else if won > bid {
                                            "preview-over"
                                        } else {
                                            "preview-under"
                                        };

                                        let is_minus_disabled = won <= 0;
                                        let is_plus_disabled = won >= cards;

                                        view! {
                                            <div class="player-control-tile">
                                                <div class="tile-player-name">{p.name}</div>
                                                <div class="tile-bid-badge">{format!("Bid: {}", bid)}</div>
                                                <div class="stepper-row">
                                                    <button
                                                        type="button"
                                                        class="btn-step"
                                                        disabled=is_minus_disabled
                                                        on:click=move |_| on_update_win(idx, -1)
                                                    >
                                                        "−"
                                                    </button>
                                                    <input
                                                        type="number"
                                                        class="input-step-value"
                                                        min="0"
                                                        max=cards
                                                        prop:value=won
                                                        on:input=move |ev| {
                                                            if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                                                                on_set_win(idx, v);
                                                            }
                                                        }
                                                    />
                                                    <button
                                                        type="button"
                                                        class="btn-step"
                                                        disabled=is_plus_disabled
                                                        on:click=move |_| on_update_win(idx, 1)
                                                    >
                                                        "+"
                                                    </button>
                                                </div>
                                                <div class=format!("tile-preview {}", preview_class)>
                                                    {result_preview}
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>

                                <div class="phase-footer-bar">
                                    <button type="button" class="btn-secondary" on:click=on_back_to_bids>
                                        "← Back to Edit Bids"
                                    </button>

                                    <div class="wins-validation-status">
                                        {move || {
                                            let cur_sum = sum_wins();
                                            let target = cards;
                                            if cur_sum == target {
                                                view! {
                                                    <span class="status-valid">
                                                        "✓ All " {target} " tricks accounted for"
                                                    </span>
                                                }.into_any()
                                            } else if cur_sum < target {
                                                view! {
                                                    <span class="status-warning">
                                                        "⚠️ " {target - cur_sum} " trick(s) remaining (Sum: " {cur_sum} "/" {target} ")"
                                                    </span>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <span class="status-danger">
                                                        "⛔ Total tricks exceeds " {target} " by " {cur_sum - target} "!"
                                                    </span>
                                                }.into_any()
                                            }
                                        }}
                                    </div>

                                    <button
                                        type="button"
                                        class="btn-primary btn-large"
                                        disabled=move || !wins_valid()
                                        on:click=on_submit_round
                                    >
                                        "Complete Round " {current_round.get()} " ✓"
                                    </button>
                                </div>
                            </div>
                        }.into_any()
                    } else {
                        view! { <span /> }.into_any()
                    }
                }}
            </div>

            // Scoreboard Ledger Table
            <div class="ledger-container">
                <div class="ledger-header">
                    <h3>"📋 Score Ledger"</h3>
                    <span class="ledger-subtitle">"Round-by-round breakdown and cumulative totals"</span>
                </div>
                <div class="ledger-scroll">
                    <table class="ledger-table">
                        <thead>
                            <tr>
                                <th class="col-round">"Round"</th>
                                <th class="col-cards">"Cards"</th>
                                {move || {
                                    players.get().into_iter().map(|p| {
                                        view! {
                                            <th class="col-player-group" colspan="3">
                                                <div class="th-player-title">{p.name}</div>
                                                <div class="th-subheaders">
                                                    <span>"Bid/Won"</span>
                                                    <span>"Pts"</span>
                                                    <span>"Bags"</span>
                                                </div>
                                            </th>
                                        }
                                    }).collect_view()
                                }}
                                <th class="col-actions">"Edit"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {move || {
                                let cur_r = current_round.get();
                                let cur_phase = phase.get();
                                let completed = completed_rounds.get();
                                let p_list = players.get();

                                (1..=13).map(|r_num| {
                                    let is_current = cur_r == r_num && cur_phase != AppPhase::GameOver;
                                    let round_record = completed.get(r_num - 1).cloned();

                                    view! {
                                        <tr class=if is_current { "row-current" } else { "" }>
                                            <td class="cell-round">
                                                <span class="round-circle">{r_num}</span>
                                            </td>
                                            <td class="cell-cards">{r_num}</td>

                                            {p_list.iter().enumerate().map(|(p_idx, _)| {
                                                if let Some(ref record) = round_record {
                                                    if let Some(data) = record.player_data.get(p_idx) {
                                                        let is_exact = data.won == data.guess;
                                                        let is_over = data.won > data.guess;
                                                        let score_str = if data.score_delta > 0 {
                                                            format!("+{}", data.score_delta)
                                                        } else {
                                                            data.score_delta.to_string()
                                                        };

                                                        let badge_class = if is_exact {
                                                            "badge-score exact"
                                                        } else if is_over {
                                                            "badge-score over"
                                                        } else {
                                                            "badge-score under"
                                                        };

                                                        let bag_display = if data.bags_delta > 0 {
                                                            format!("+{}", data.bags_delta)
                                                        } else {
                                                            "—".to_string()
                                                        };

                                                        view! {
                                                            <td class="cell-bid-won">{format!("{}/{}", data.guess, data.won)}</td>
                                                            <td class="cell-pts"><span class=badge_class>{score_str}</span></td>
                                                            <td class="cell-bags">{bag_display}</td>
                                                        }.into_any()
                                                    } else {
                                                        view! { <td colspan="3">"—"</td> }.into_any()
                                                    }
                                                } else if is_current {
                                                    view! {
                                                        <td class="cell-pending" colspan="3">
                                                            <span class="pulsing-text">"In Progress…"</span>
                                                        </td>
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <td class="cell-future" colspan="3">"·"</td>
                                                    }.into_any()
                                                }
                                            }).collect_view()}

                                            <td class="cell-action">
                                                {if round_record.is_some() {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="btn-icon"
                                                            title="Edit this round"
                                                            on:click=move |_| on_edit_round(r_num - 1)
                                                        >
                                                            "✏️"
                                                        </button>
                                                    }.into_any()
                                                } else {
                                                    view! { <span /> }.into_any()
                                                }}
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()
                            }}
                        </tbody>
                        <tfoot>
                            <tr class="row-totals">
                                <td colspan="2"><strong>"Total"</strong></td>
                                {move || {
                                    let p_list = players.get();
                                    let rounds = completed_rounds.get();
                                    p_list.into_iter().map(|p| {
                                        let history: Vec<PlayerRoundData> = rounds
                                            .iter()
                                            .filter_map(|r| r.player_data.get(p.id).cloned())
                                            .collect();
                                        let totals = compute_player_totals(&history);

                                        view! {
                                            <td colspan="3" class="cell-total-score">
                                                <div class="total-score-val">{format!("{} pts", totals.total_score)}</div>
                                                <div class="total-bags-val">
                                                    {format!("🎒 {} bags ({} pen.)", totals.current_bags, totals.bag_penalties_count)}
                                                </div>
                                            </td>
                                        }
                                    }).collect_view()
                                }}
                                <td></td>
                            </tr>
                        </tfoot>
                    </table>
                </div>
            </div>

            // Edit Modal if editing a completed round
            {move || {
                if let Some(r_idx) = editing_round.get() {
                    let completed = completed_rounds.get();
                    if let Some(record) = completed.get(r_idx).cloned() {
                        view! {
                            <EditRoundModal
                                round_idx=r_idx
                                round_record=record
                                players=players.get()
                                on_save=on_save_edit
                                on_cancel=on_cancel_edit
                            />
                        }.into_any()
                    } else {
                        view! { <span /> }.into_any()
                    }
                } else {
                    view! { <span /> }.into_any()
                }
            }}
        </div>
    }
}

// -------------------------------------------------------------
// EDIT ROUND MODAL
// -------------------------------------------------------------
#[component]
fn EditRoundModal<S, C>(
    round_idx: usize,
    round_record: RoundRecord,
    players: Vec<Player>,
    on_save: S,
    on_cancel: C,
) -> impl IntoView
where
    S: Fn(usize, Vec<PlayerRoundData>) + Copy + Send + Sync + 'static,
    C: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
{
    let round_num = round_record.round_num;
    let cards = round_record.cards as i32;
    let initial_data = round_record.player_data.clone();

    let (edited_bids, set_edited_bids) = signal(
        initial_data.iter().map(|d| d.guess).collect::<Vec<i32>>()
    );
    let (edited_wins, set_edited_wins) = signal(
        initial_data.iter().map(|d| d.won).collect::<Vec<i32>>()
    );

    let sum_wins = move || edited_wins.get().iter().sum::<i32>();
    let wins_valid = move || sum_wins() == cards;

    let p_for_save = players.clone();
    let handle_save = move |_| {
        let bids = edited_bids.get();
        let wins = edited_wins.get();
        let updated: Vec<PlayerRoundData> = p_for_save
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let guess = bids.get(i).copied().unwrap_or(0);
                let won = wins.get(i).copied().unwrap_or(0);
                let (score_delta, bags_delta) = calculate_round_result(guess, won);
                PlayerRoundData {
                    guess,
                    won,
                    score_delta,
                    bags_delta,
                }
            })
            .collect();
        on_save(round_idx, updated);
    };

    view! {
        <div class="modal-backdrop">
            <div class="modal-card">
                <h3>{format!("✏️ Correct Round {} (Cards: {})", round_num, cards)}</h3>
                <p class="subtitle">"Adjust bids or tricks won for this past round."</p>

                <div class="modal-players-list">
                    {players.into_iter().enumerate().map(|(idx, p)| {
                        let bid = move || edited_bids.get().get(idx).copied().unwrap_or(0);
                        let won = move || edited_wins.get().get(idx).copied().unwrap_or(0);

                        view! {
                            <div class="modal-player-row">
                                <span class="modal-player-name">{p.name}</span>
                                <div class="modal-inputs-group">
                                    <label>"Bid:"</label>
                                    <input
                                        type="number"
                                        class="modal-num-input"
                                        min="0"
                                        max=cards
                                        prop:value=bid
                                        on:input=move |ev| {
                                            if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                                                set_edited_bids.update(|b| {
                                                    if let Some(item) = b.get_mut(idx) {
                                                        *item = v.clamp(0, cards);
                                                    }
                                                });
                                            }
                                        }
                                    />
                                    <label>"Won:"</label>
                                    <input
                                        type="number"
                                        class="modal-num-input"
                                        min="0"
                                        max=cards
                                        prop:value=won
                                        on:input=move |ev| {
                                            if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                                                set_edited_wins.update(|w| {
                                                    if let Some(item) = w.get_mut(idx) {
                                                        *item = v.clamp(0, cards);
                                                    }
                                                });
                                            }
                                        }
                                    />
                                </div>
                            </div>
                        }
                    }).collect_view()}
                </div>

                <div class="modal-validation">
                    {move || {
                        let s = sum_wins();
                        if s == cards {
                            view! {
                                <span class="status-valid">"✓ Sum of wins matches " {cards} " tricks."</span>
                            }.into_any()
                        } else {
                            view! {
                                <span class="status-danger">
                                    "⚠️ Sum of tricks won (" {s} ") must equal " {cards} "!"
                                </span>
                            }.into_any()
                        }
                    }}
                </div>

                <div class="modal-actions">
                    <button type="button" class="btn-secondary" on:click=on_cancel>"Cancel"</button>
                    <button
                        type="button"
                        class="btn-primary"
                        disabled=move || !wins_valid()
                        on:click=handle_save
                    >
                        "Save Corrections ✓"
                    </button>
                </div>
            </div>
        </div>
    }
}

// -------------------------------------------------------------
// GAME OVER VIEW
// -------------------------------------------------------------
#[component]
fn GameOverView<N>(
    players: ReadSignal<Vec<Player>>,
    completed_rounds: ReadSignal<Vec<RoundRecord>>,
    on_new_game: N,
) -> impl IntoView
where
    N: Fn(leptos::ev::MouseEvent) + Send + Sync + 'static,
{
    let standings = move || {
        let p = players.get();
        let r = completed_rounds.get();
        compute_all_standings(&p, &r)
    };

    let winner_name = move || {
        standings().first().map(|s| s.name.clone()).unwrap_or_default()
    };

    view! {
        <div class="gameover-container">
            <div class="victory-banner">
                <div class="banner-icon">"🎉 🏆 ♠️"</div>
                <h2>"Game Complete! 13 Rounds Played"</h2>
                <div class="winner-announcement">
                    <span>"Winner: "</span>
                    <strong>{winner_name}</strong>
                </div>
            </div>

            // Podium Displays for Top 3
            <div class="podium-grid">
                {move || {
                    let st = standings();
                    st.into_iter().take(3).map(|s| {
                        let (podium_class, medal) = match s.rank {
                            1 => ("podium-1st", "🥇 1st Place"),
                            2 => ("podium-2nd", "🥈 2nd Place"),
                            3 => ("podium-3rd", "🥉 3rd Place"),
                            _ => ("podium-other", "Rank"),
                        };
                        view! {
                            <div class=format!("podium-card {}", podium_class)>
                                <div class="podium-medal">{medal}</div>
                                <div class="podium-name">{s.name}</div>
                                <div class="podium-score">{format!("{} pts", s.total_score)}</div>
                                <div class="podium-stats">
                                    <div>{format!("Tricks Won: {}", s.total_tricks_won)}</div>
                                    <div>{format!("Total Bags: {}", s.total_bags_accumulated)}</div>
                                    <div>{format!("Penalties: {} (-{} pts)", s.bag_penalties_count, s.bag_penalties_count * 50)}</div>
                                </div>
                            </div>
                        }
                    }).collect_view()
                }}
            </div>

            // Standings Table
            <div class="final-standings-card">
                <h3>"Final Results Breakdown"</h3>
                <table class="final-table">
                    <thead>
                        <tr>
                            <th>"Rank"</th>
                            <th>"Player"</th>
                            <th>"Total Score"</th>
                            <th>"Tricks Won"</th>
                            <th>"Total Bags"</th>
                            <th>"Penalties"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || {
                            standings().into_iter().map(|s| {
                                view! {
                                    <tr>
                                        <td><strong>{format!("#{}", s.rank)}</strong></td>
                                        <td>{s.name}</td>
                                        <td class="final-score-cell">{format!("{} pts", s.total_score)}</td>
                                        <td>{s.total_tricks_won}</td>
                                        <td>{s.total_bags_accumulated}</td>
                                        <td>{format!("{} (-{} pts)", s.bag_penalties_count, s.bag_penalties_count * 50)}</td>
                                    </tr>
                                }
                            }).collect_view()
                        }}
                    </tbody>
                </table>
            </div>

            <button type="button" class="btn-primary btn-large btn-block" on:click=on_new_game>
                "Start New Game ➔"
            </button>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
