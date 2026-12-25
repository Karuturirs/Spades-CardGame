mod game;

use game::*;
use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppPhase {
    Setup,
    Bidding,
    EnteringWins,
    Round13Prompt,
    GameOver,
}

#[component]
pub fn App() -> impl IntoView {
    // Persistent game history state (last 10 games stored in localStorage)
    let initial_history = load_game_history();
    let initial_active_id = load_active_session_id();

    // Check if an in-progress game should be resumed immediately on startup/refresh
    let resumed_active_game = initial_active_id.as_deref().and_then(|id| {
        initial_history.iter().find(|g| g.id == id && !g.is_completed).cloned()
    });

    let initial_phase = match &resumed_active_game {
        Some(game) => match game.phase_name.as_str() {
            "EnteringWins" => AppPhase::EnteringWins,
            "Round13Prompt" => AppPhase::Round13Prompt,
            _ => AppPhase::Bidding,
        },
        None => AppPhase::Setup,
    };

    let initial_players = resumed_active_game
        .as_ref()
        .map(|g| g.players.clone())
        .unwrap_or_default();

    let initial_p_count = if !initial_players.is_empty() {
        initial_players.len()
    } else {
        4usize
    };

    let initial_current_round = resumed_active_game
        .as_ref()
        .map(|g| g.current_round.max(1))
        .unwrap_or(1usize);

    let initial_total_rounds = resumed_active_game
        .as_ref()
        .map(|g| g.total_rounds.max(13))
        .unwrap_or(13usize);

    let initial_completed_rounds = resumed_active_game
        .as_ref()
        .map(|g| g.completed_rounds.clone())
        .unwrap_or_default();

    let initial_bids = resumed_active_game
        .as_ref()
        .map(|g| {
            if g.current_bids.len() == g.players.len() {
                g.current_bids.clone()
            } else {
                vec![0; g.players.len()]
            }
        })
        .unwrap_or_else(|| vec![0; initial_p_count]);

    let initial_wins = resumed_active_game
        .as_ref()
        .map(|g| {
            if g.current_wins.len() == g.players.len() {
                g.current_wins.clone()
            } else {
                vec![0; g.players.len()]
            }
        })
        .unwrap_or_else(|| vec![0; initial_p_count]);

    let initial_game_id = resumed_active_game.as_ref().map(|g| g.id.clone());
    let initial_game_timestamp = resumed_active_game
        .as_ref()
        .map(|g| g.timestamp.clone())
        .unwrap_or_default();

    let initial_player_names = if !initial_players.is_empty() {
        initial_players.iter().map(|p| p.name.clone()).collect()
    } else {
        vec![
            "Player 1".to_string(),
            "Player 2".to_string(),
            "Player 3".to_string(),
            "Player 4".to_string(),
        ]
    };

    // Game configuration state
    let (num_players, set_num_players) = signal(initial_p_count);
    let (player_names, set_player_names) = signal(initial_player_names);

    // Active game ID and timestamp
    let (active_game_id, set_active_game_id) = signal(initial_game_id);
    let (active_game_timestamp, set_active_game_timestamp) = signal(initial_game_timestamp);

    // Active game state
    let (phase, set_phase) = signal(initial_phase);
    let (players, set_players) = signal(initial_players);
    let (current_round, set_current_round) = signal(initial_current_round);
    let (total_rounds, set_total_rounds) = signal(initial_total_rounds);
    let (completed_rounds, set_completed_rounds) = signal(initial_completed_rounds);

    // Persistent game history state (last 10 games stored in localStorage)
    let (game_history, set_game_history) = signal(initial_history);

    // Current round input buffers
    let (current_bids, set_current_bids) = signal(initial_bids);
    let (current_wins, set_current_wins) = signal(initial_wins);

    // Modal or editing state for previous round
    let (editing_round, set_editing_round) = signal(Option::<usize>::None);

    // Persist active game state to localStorage
    let persist_current_game = move |override_phase: Option<AppPhase>, is_done: bool| {
        let eff_phase = override_phase.unwrap_or_else(|| phase.get());
        let phase_str = match eff_phase {
            AppPhase::Setup => "Setup",
            AppPhase::Bidding => "Bidding",
            AppPhase::EnteringWins => "EnteringWins",
            AppPhase::Round13Prompt => "Round13Prompt",
            AppPhase::GameOver => "GameOver",
        };

        let id = active_game_id.get().unwrap_or_else(generate_game_id);
        let timestamp = {
            let t = active_game_timestamp.get();
            if t.is_empty() {
                get_current_timestamp()
            } else {
                t
            }
        };

        let snapshot = create_game_snapshot(
            id.clone(),
            timestamp,
            total_rounds.get(),
            current_round.get(),
            phase_str.to_string(),
            &players.get(),
            &completed_rounds.get(),
            &current_bids.get(),
            &current_wins.get(),
            is_done,
        );

        let updated = save_or_update_game(snapshot);
        set_game_history.set(updated);
        if is_done {
            save_active_session_id(None);
        } else {
            save_active_session_id(Some(&id));
        }
    };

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
        let new_id = generate_game_id();
        let timestamp = get_current_timestamp();

        set_active_game_id.set(Some(new_id.clone()));
        set_active_game_timestamp.set(timestamp.clone());
        set_players.set(new_players.clone());
        set_completed_rounds.set(Vec::new());
        set_total_rounds.set(13);
        set_current_round.set(1);
        set_current_bids.set(vec![0; p_count]);
        set_current_wins.set(vec![0; p_count]);
        set_editing_round.set(None);
        set_phase.set(AppPhase::Bidding);

        let snapshot = create_game_snapshot(
            new_id.clone(),
            timestamp,
            13,
            1,
            "Bidding".to_string(),
            &new_players,
            &[],
            &vec![0; p_count],
            &vec![0; p_count],
            false,
        );
        let updated = save_or_update_game(snapshot);
        set_game_history.set(updated);
        save_active_session_id(Some(&new_id));
    };

    // Resume an in-progress game from history or banner
    let resume_game = move |game: GameRecord| {
        let p_count = game.players.len();
        set_active_game_id.set(Some(game.id.clone()));
        set_active_game_timestamp.set(game.timestamp.clone());
        set_players.set(game.players.clone());
        set_completed_rounds.set(game.completed_rounds.clone());
        set_current_round.set(game.current_round.max(1));
        set_total_rounds.set(game.total_rounds.max(13));

        let bids = if game.current_bids.len() == p_count {
            game.current_bids
        } else {
            vec![0; p_count]
        };
        let wins = if game.current_wins.len() == p_count {
            game.current_wins
        } else {
            vec![0; p_count]
        };
        set_current_bids.set(bids);
        set_current_wins.set(wins);
        set_editing_round.set(None);

        let target_phase = match game.phase_name.as_str() {
            "EnteringWins" => AppPhase::EnteringWins,
            "Round13Prompt" => AppPhase::Round13Prompt,
            _ => AppPhase::Bidding,
        };
        set_phase.set(target_phase);
        save_active_session_id(Some(&game.id));
    };

    // Delete an individual game from history
    let delete_game = move |game_id: String| {
        let updated = delete_game_by_id(&game_id);
        set_game_history.set(updated);
        if active_game_id.get().as_deref() == Some(&game_id) {
            set_active_game_id.set(None);
            save_active_session_id(None);
        }
    };

    // Reset back to setup screen (keeps in-progress games preserved in history)
    let reset_game = move |_| {
        save_active_session_id(None);
        set_phase.set(AppPhase::Setup);
        set_editing_round.set(None);
    };

    // Lock bids and move to EnteringWins
    let lock_bids = move |_| {
        let p_count = players.get().len();
        set_current_wins.set(vec![0; p_count]);
        set_phase.set(AppPhase::EnteringWins);
        persist_current_game(Some(AppPhase::EnteringWins), false);
    };

    // Back from wins to bids
    let back_to_bids = move |_| {
        set_phase.set(AppPhase::Bidding);
        persist_current_game(Some(AppPhase::Bidding), false);
    };

    // Clear saved history
    let clear_history = move |_| {
        clear_game_history();
        set_game_history.set(Vec::new());
        set_active_game_id.set(None);
    };

    // Submit tricks won for current round
    let submit_round = move |_| {
        let r_num = current_round.get();
        let cards = get_round_cards(r_num);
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

        let dealer_id = get_dealer_index(r_num, p_list.len());
        set_completed_rounds.update(|records| {
            records.push(RoundRecord {
                round_num: r_num,
                cards,
                dealer_id,
                player_data: round_data,
            });
        });

        if r_num == 13 && total_rounds.get() == 13 {
            // Prompt user if they want to play reverse rounds (12 to 1) or finish now
            set_phase.set(AppPhase::Round13Prompt);
            persist_current_game(Some(AppPhase::Round13Prompt), false);
        } else if r_num >= total_rounds.get() {
            set_phase.set(AppPhase::GameOver);
            persist_current_game(Some(AppPhase::GameOver), true);
        } else {
            let next_r = r_num + 1;
            set_current_round.set(next_r);
            set_current_bids.set(vec![0; p_list.len()]);
            set_current_wins.set(vec![0; p_list.len()]);
            set_phase.set(AppPhase::Bidding);
            persist_current_game(Some(AppPhase::Bidding), false);
        }
    };

    // User chooses to play reverse rounds (12 down to 1 cards, 25 rounds total)
    let continue_to_reverse_rounds = move |_| {
        set_total_rounds.set(25);
        set_current_round.set(14);
        let p_count = players.get().len();
        set_current_bids.set(vec![0; p_count]);
        set_current_wins.set(vec![0; p_count]);
        set_phase.set(AppPhase::Bidding);
        persist_current_game(Some(AppPhase::Bidding), false);
    };

    // User chooses to conclude game at round 13
    let finish_game_at_round_13 = move |_| {
        set_total_rounds.set(13);
        set_phase.set(AppPhase::GameOver);
        persist_current_game(Some(AppPhase::GameOver), true);
    };

    // Update individual player bid
    let update_bid = move |player_idx: usize, delta: i32| {
        let max_cards = get_round_cards(current_round.get()) as i32;
        set_current_bids.update(|bids| {
            if let Some(b) = bids.get_mut(player_idx) {
                *b = (*b + delta).clamp(0, max_cards);
            }
        });
        persist_current_game(None, false);
    };

    // Set individual player bid directly
    let set_bid_value = move |player_idx: usize, val: i32| {
        let max_cards = get_round_cards(current_round.get()) as i32;
        set_current_bids.update(|bids| {
            if let Some(b) = bids.get_mut(player_idx) {
                *b = val.clamp(0, max_cards);
            }
        });
        persist_current_game(None, false);
    };

    // Update individual player tricks won
    let update_win = move |player_idx: usize, delta: i32| {
        let max_cards = get_round_cards(current_round.get()) as i32;
        set_current_wins.update(|wins| {
            if let Some(w) = wins.get_mut(player_idx) {
                *w = (*w + delta).clamp(0, max_cards);
            }
        });
        persist_current_game(None, false);
    };

    // Set individual player tricks won directly
    let set_win_value = move |player_idx: usize, val: i32| {
        let max_cards = get_round_cards(current_round.get()) as i32;
        set_current_wins.update(|wins| {
            if let Some(w) = wins.get_mut(player_idx) {
                *w = val.clamp(0, max_cards);
            }
        });
        persist_current_game(None, false);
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
        persist_current_game(None, false);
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
                    {move || {
                        if total_rounds.get() > 13 {
                            view! { <span>"25 Rounds (1 → 13 → 1 Cards) • 🎒 5 Bags = -50"</span> }.into_any()
                        } else {
                            view! { <span>"13 Rounds (1 → 13 Cards) • 🎒 5 Bags = -50"</span> }.into_any()
                        }
                    }}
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
                            game_history=game_history
                            on_count_change=update_player_count
                            on_start=start_game
                            on_clear_history=clear_history
                            on_delete_history=delete_game
                            on_resume_game=resume_game
                        />
                    }.into_any(),

                    AppPhase::Bidding | AppPhase::EnteringWins | AppPhase::Round13Prompt => view! {
                        <ActiveGameView
                            phase=phase
                            players=players
                            current_round=current_round
                            total_rounds=total_rounds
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
                            on_continue_reverse=continue_to_reverse_rounds
                            on_finish_game=finish_game_at_round_13
                        />
                    }.into_any(),

                    AppPhase::GameOver => view! {
                        <GameOverView
                            players=players
                            completed_rounds=completed_rounds
                            game_history=game_history
                            on_new_game=reset_game
                            on_clear_history=clear_history
                            on_delete_history=delete_game
                            on_resume_game=resume_game
                        />
                    }.into_any(),
                }}
            </main>
        </div>
    }
}

// -------------------------------------------------------------
// RECENT GAME HISTORY VIEW
// -------------------------------------------------------------
#[component]
fn RecentHistoryView<CH, DH, RH>(
    game_history: ReadSignal<Vec<GameRecord>>,
    on_clear: CH,
    on_delete: DH,
    on_resume: RH,
) -> impl IntoView
where
    CH: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
    DH: Fn(String) + Copy + Send + Sync + 'static,
    RH: Fn(GameRecord) + Copy + Send + Sync + 'static,
{
    view! {
        <div class="history-card">
            <div class="history-card-header">
                <div class="history-title-group">
                    <span class="history-icon">"📜"</span>
                    <h3>"Recent Game History"</h3>
                    <span class="history-badge">
                        {move || format!("{}/{} Games Saved", game_history.get().len(), MAX_SAVED_GAMES)}
                    </span>
                </div>
                {move || {
                    let history = game_history.get();
                    if !history.is_empty() {
                        view! {
                            <button type="button" class="btn-clear-history" on:click=on_clear>
                                "Clear All History"
                            </button>
                        }.into_any()
                    } else {
                        view! { <span /> }.into_any()
                    }
                }}
            </div>
            {move || {
                let history = game_history.get();
                if history.is_empty() {
                    view! {
                        <p class="history-empty">
                            "No games saved in storage yet. In-progress and completed games are automatically saved here."
                        </p>
                    }.into_any()
                } else {
                    view! {
                        <div class="history-list">
                            {history.into_iter().map(|game| {
                                let g_del_id = game.id.clone();
                                let g_resume = game.clone();
                                let is_done = game.is_completed;
                                view! {
                                    <div class="history-game-item">
                                        <div class="history-game-summary">
                                            <div class="history-meta">
                                                <span class="history-date">"📅 " {game.timestamp}</span>
                                                <span class="history-rounds-tag">
                                                    {if is_done {
                                                        format!("{} Rounds", game.total_rounds)
                                                    } else {
                                                        format!("Round {} of {}", game.current_round.max(1), game.total_rounds)
                                                    }}
                                                </span>
                                                {if is_done {
                                                    view! { <span class="history-status-badge completed">"✓ Completed"</span> }.into_any()
                                                } else {
                                                    view! { <span class="history-status-badge in-progress">"● In Progress"</span> }.into_any()
                                                }}
                                            </div>
                                            <div class="history-actions">
                                                {if !is_done {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="btn-resume-item"
                                                            title="Continue playing this game"
                                                            on:click=move |_| on_resume(g_resume.clone())
                                                        >
                                                            "▶ Continue"
                                                        </button>
                                                    }.into_any()
                                                } else {
                                                    view! { <span /> }.into_any()
                                                }}
                                                <button
                                                    type="button"
                                                    class="btn-delete-game"
                                                    title="Delete this game record"
                                                    on:click=move |_| on_delete(g_del_id.clone())
                                                >
                                                    "🗑️"
                                                </button>
                                            </div>
                                        </div>
                                        <div class="history-game-details">
                                            <div class="history-winner">
                                                {if is_done {
                                                    view! {
                                                        <span>
                                                            "🏆 Winner: " <strong>{game.winner_name}</strong>
                                                            <span class="winner-score">{format!(" ({} pts)", game.winner_score)}</span>
                                                        </span>
                                                    }.into_any()
                                                } else if !game.completed_rounds.is_empty() {
                                                    view! {
                                                        <span>
                                                            "🎯 Leader: " <strong>{game.winner_name}</strong>
                                                            <span class="winner-score">{format!(" ({} pts)", game.winner_score)}</span>
                                                        </span>
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <span>"🎯 Match in progress • Round 1"</span>
                                                    }.into_any()
                                                }}
                                            </div>
                                        </div>
                                        <div class="history-standings-row">
                                            {game.standings.into_iter().map(|p| {
                                                let medal = match p.rank {
                                                    1 => "🥇",
                                                    2 => "🥈",
                                                    3 => "🥉",
                                                    _ => "•",
                                                };
                                                view! {
                                                    <span class=format!("history-player-chip rank-{}", p.rank)>
                                                        {medal} " " {p.name} ": " <strong>{format!("{} pts", p.total_score)}</strong>
                                                    </span>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}

// -------------------------------------------------------------
// SETUP VIEW
// -------------------------------------------------------------
#[component]
fn SetupView<F, G, CH, DH, RH>(
    num_players: ReadSignal<usize>,
    player_names: ReadSignal<Vec<String>>,
    set_player_names: WriteSignal<Vec<String>>,
    game_history: ReadSignal<Vec<GameRecord>>,
    on_count_change: F,
    on_start: G,
    on_clear_history: CH,
    on_delete_history: DH,
    on_resume_game: RH,
) -> impl IntoView
where
    F: Fn(usize) + Copy + Send + Sync + 'static,
    G: Fn(leptos::ev::MouseEvent) + Send + Sync + 'static,
    CH: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
    DH: Fn(String) + Copy + Send + Sync + 'static,
    RH: Fn(GameRecord) + Copy + Send + Sync + 'static,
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

            // Active in-progress game banner if one exists
            {move || {
                let history = game_history.get();
                if let Some(in_prog) = history.iter().find(|g| !g.is_completed).cloned() {
                    let in_prog_del = in_prog.clone();
                    let in_prog_resume = in_prog.clone();
                    let player_names_str = in_prog.players.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ");
                    view! {
                        <div class="resume-game-banner">
                            <div class="resume-banner-content">
                                <div class="resume-banner-header">
                                    <span class="resume-banner-badge">"⚡ Active Match Saved"</span>
                                    <span class="resume-banner-time">{in_prog.timestamp}</span>
                                </div>
                                <div class="resume-banner-title">
                                    {format!("Round {} of {}", in_prog.current_round.max(1), in_prog.total_rounds)}
                                </div>
                                <div class="resume-banner-details">
                                    <span class="resume-players">"Players: " {player_names_str}</span>
                                    {if !in_prog.completed_rounds.is_empty() {
                                        view! {
                                            <span class="resume-leader">
                                                " • Leader: " <strong>{in_prog.winner_name.clone()}</strong>
                                                {format!(" ({} pts)", in_prog.winner_score)}
                                            </span>
                                        }.into_any()
                                    } else {
                                        view! { <span class="resume-leader">" • Bids being placed"</span> }.into_any()
                                    }}
                                </div>
                            </div>
                            <div class="resume-banner-actions">
                                <button
                                    type="button"
                                    class="btn-primary btn-resume"
                                    on:click=move |_| on_resume_game(in_prog_resume.clone())
                                >
                                    "▶ Continue Game"
                                </button>
                                <button
                                    type="button"
                                    class="btn-discard"
                                    title="Discard this in-progress game"
                                    on:click=move |_| on_delete_history(in_prog_del.id.clone())
                                >
                                    "✕ Discard"
                                </button>
                            </div>
                        </div>
                    }.into_any()
                } else {
                    view! { <span /> }.into_any()
                }
            }}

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
                <h4>"📜 Rules & Dealing Summary"</h4>
                <ul>
                    <li>"Game format: Standard <strong>13 rounds</strong> (1 → 13 cards), with an option at Round 13 to play <strong>12 reverse rounds</strong> (12 → 1 cards, 25 total)."</li>
                    <li>"Card distribution: Rotates every round — <strong>Player 1</strong> distributes in Round 1, <strong>Player 2</strong> in Round 2, and so on."</li>
                    <li>"Exact guess: <strong>10 points</strong> per trick (0 points if guessed 0)."</li>
                    <li>"Overtricks: <strong>+1 point</strong> and <strong>+1 bag</strong> per overtrick."</li>
                    <li>"Undertricks: <strong>-(guess × 10) + won</strong> (e.g. guess 3, win 1 = -29)."</li>
                    <li>"Bag penalty: <strong>-50 points</strong> on reaching every 5 bags."</li>
                </ul>
            </div>

            <button type="button" class="btn-primary btn-large btn-block" on:click=on_start>
                "Start Game (13 Rounds) ➔"
            </button>

            // Last 10 Games History
            <RecentHistoryView
                game_history=game_history
                on_clear=on_clear_history
                on_delete=on_delete_history
                on_resume=on_resume_game
            />
        </div>
    }
}

// -------------------------------------------------------------
// ACTIVE GAME VIEW
// -------------------------------------------------------------
#[component]
fn ActiveGameView<B, SB, W, SW, LB, BB, SR, ER, SE, CE, CR, FG>(
    phase: ReadSignal<AppPhase>,
    players: ReadSignal<Vec<Player>>,
    current_round: ReadSignal<usize>,
    total_rounds: ReadSignal<usize>,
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
    on_continue_reverse: CR,
    on_finish_game: FG,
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
    CR: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
    FG: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
{
    // Derive standings
    let standings = move || {
        let p = players.get();
        let r = completed_rounds.get();
        compute_all_standings(&p, &r)
    };

    let total_cards = move || get_round_cards(current_round.get());

    // Sum of bids in current round
    let sum_bids = move || current_bids.get().iter().sum::<i32>();

    // Sum of wins entered in current round
    let sum_wins = move || current_wins.get().iter().sum::<i32>();

    // Validate wins match round cards
    let wins_valid = move || sum_wins() == total_cards() as i32;

    // Distributor / dealer for the current round (Player 1 starts, rotates each round)
    let current_dealer_idx = move || {
        let count = players.get().len();
        get_dealer_index(current_round.get(), count)
    };

    let current_dealer_name = move || {
        let p_list = players.get();
        get_dealer(current_round.get(), &p_list)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "—".to_string())
    };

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
                        <span class="round-dealer-badge" title="Player who distributes cards this round">
                            <span class="dealer-badge-icon">"🔀"</span>
                            <span class="dealer-badge-label">"Distributing:"</span>
                            <strong class="dealer-badge-name">{current_dealer_name}</strong>
                        </span>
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
                        let active_dealer_idx = current_dealer_idx();

                        view! {
                            <div class="input-phase-content">
                                <p class="phase-instructions">
                                    "Enter how many tricks each player predicts they will win (0 to "
                                    {cards}
                                    "):"
                                </p>
                                <div class="player-controls-grid">
                                    {p_list.into_iter().enumerate().map(|(idx, p)| {
                                        let is_dealer = idx == active_dealer_idx;
                                        let bid = bids.get(idx).copied().unwrap_or(0);
                                        let is_minus_disabled = bid <= 0;
                                        let is_plus_disabled = bid >= cards;
                                        view! {
                                            <div class=if is_dealer { "player-control-tile is-dealer" } else { "player-control-tile" }>
                                                <div class="tile-header-row">
                                                    <div class="tile-player-name">{p.name}</div>
                                                    {if is_dealer {
                                                        view! {
                                                            <span class="badge-dealer" title="Distributes cards this round">
                                                                "🔀 Dealer"
                                                            </span>
                                                        }.into_any()
                                                    } else {
                                                        view! { <span /> }.into_any()
                                                    }}
                                                </div>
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
                        let active_dealer_idx = current_dealer_idx();

                        view! {
                            <div class="input-phase-content">
                                <p class="phase-instructions">
                                    "Enter actual tricks won by each player in this round:"
                                </p>
                                <div class="player-controls-grid">
                                    {p_list.into_iter().enumerate().map(|(idx, p)| {
                                        let is_dealer = idx == active_dealer_idx;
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
                                            <div class=if is_dealer { "player-control-tile is-dealer" } else { "player-control-tile" }>
                                                <div class="tile-header-row">
                                                    <div class="tile-player-name">{p.name}</div>
                                                    {if is_dealer {
                                                        view! {
                                                            <span class="badge-dealer" title="Distributes cards this round">
                                                                "🔀 Dealer"
                                                            </span>
                                                        }.into_any()
                                                    } else {
                                                        view! { <span /> }.into_any()
                                                    }}
                                                </div>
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
                                <th class="col-dealer">"Distributor"</th>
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
                                let max_r = total_rounds.get();

                                (1..=max_r).map(|r_num| {
                                    let is_current = cur_r == r_num && cur_phase != AppPhase::GameOver && cur_phase != AppPhase::Round13Prompt;
                                    let round_record = completed.get(r_num - 1).cloned();
                                    let d_name = get_dealer(r_num, &p_list)
                                        .map(|p| p.name.clone())
                                        .unwrap_or_else(|| "—".to_string());
                                    let cards = get_round_cards(r_num);

                                    view! {
                                        <tr class=if is_current { "row-current" } else { "" }>
                                            <td class="cell-round">
                                                <span class="round-circle">{r_num}</span>
                                                <span class="round-cards-badge">{format!("{}🃏", cards)}</span>
                                            </td>
                                            <td class="cell-dealer">
                                                <span class=if is_current { "dealer-tag current-dealer" } else { "dealer-tag" }>
                                                    "🔀 " {d_name}
                                                </span>
                                            </td>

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

            // Round 13 Extension Decision Modal
            {move || {
                if phase.get() == AppPhase::Round13Prompt {
                    let st = standings();
                    view! {
                        <Round13PromptModal
                            standings=st
                            on_continue=on_continue_reverse
                            on_finish=on_finish_game
                        />
                    }.into_any()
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

    let dealer_name = get_dealer(round_num, &players)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "—".to_string());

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
                <p class="subtitle">
                    "Adjust bids or tricks won for this past round • Distributing cards: "
                    <strong class="dealer-name-highlight">"🔀 " {dealer_name}</strong>
                </p>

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
// ROUND 13 EXTENSION PROMPT MODAL
// -------------------------------------------------------------
#[component]
fn Round13PromptModal<C, F>(
    standings: Vec<PlayerStanding>,
    on_continue: C,
    on_finish: F,
) -> impl IntoView
where
    C: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
    F: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
{
    let leader_name = standings.first().map(|s| s.name.clone()).unwrap_or_default();
    let leader_score = standings.first().map(|s| s.total_score).unwrap_or(0);

    view! {
        <div class="modal-backdrop">
            <div class="modal-card modal-decision-card">
                <div class="decision-icon">"🏁"</div>
                <h3>"Round 13 Complete!"</h3>
                <p class="subtitle">
                    "You've completed all 13 ascending rounds (1 → 13 cards)."
                </p>

                <div class="decision-status-box">
                    <span class="status-label">"Leader after 13 Rounds"</span>
                    <strong class="leader-highlight">
                        "🥇 " {leader_name} " (" {leader_score} " pts)"
                    </strong>
                </div>

                // All Players Scorecards Section
                <div class="decision-scorecards-box">
                    <div class="scorecards-box-title">"📋 Player Scorecards (After Round 13)"</div>
                    <div class="scorecards-grid">
                        {standings.into_iter().map(|s| {
                            let rank_icon = match s.rank {
                                1 => "🥇",
                                2 => "🥈",
                                3 => "🥉",
                                _ => "•",
                            };
                            let rank_class = format!("scorecard-item rank-{}", s.rank);
                            view! {
                                <div class=rank_class>
                                    <div class="scorecard-player-info">
                                        <span class="scorecard-rank">{rank_icon}</span>
                                        <span class="scorecard-name">{s.name}</span>
                                    </div>
                                    <div class="scorecard-player-stats">
                                        <span class="scorecard-score">{format!("{} pts", s.total_score)}</span>
                                        <span class="scorecard-pill bags" title=format!("{} total bags, {} penalties", s.total_bags_accumulated, s.bag_penalties_count)>
                                            {format!("🎒 {}/5", s.current_bags)}
                                        </span>
                                        <span class="scorecard-pill tricks" title="Tricks won">
                                            {format!("🏆 {}", s.total_tricks_won)}
                                        </span>
                                    </div>
                                </div>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <div class="decision-question">
                    <h4>"Do you want to play more rounds?"</h4>
                    <p>
                        "You can continue the game with reverse rounds (12 → 1 cards, 25 rounds total), or finish now and see the final victory podium."
                    </p>
                </div>

                <div class="decision-actions">
                    <button
                        type="button"
                        class="btn-primary btn-large decision-btn-continue"
                        on:click=on_continue
                    >
                        "🔄 Yes, Play Reverse Rounds (12 → 1)"
                    </button>
                    <button
                        type="button"
                        class="btn-secondary btn-large decision-btn-finish"
                        on:click=on_finish
                    >
                        "🏆 No, Finish Game & Compute Scores"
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
fn GameOverView<N, CH, DH, RH>(
    players: ReadSignal<Vec<Player>>,
    completed_rounds: ReadSignal<Vec<RoundRecord>>,
    game_history: ReadSignal<Vec<GameRecord>>,
    on_new_game: N,
    on_clear_history: CH,
    on_delete_history: DH,
    on_resume_game: RH,
) -> impl IntoView
where
    N: Fn(leptos::ev::MouseEvent) + Send + Sync + 'static,
    CH: Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
    DH: Fn(String) + Copy + Send + Sync + 'static,
    RH: Fn(GameRecord) + Copy + Send + Sync + 'static,
{
    let standings = move || {
        let p = players.get();
        let r = completed_rounds.get();
        compute_all_standings(&p, &r)
    };

    let winner_name = move || {
        standings().first().map(|s| s.name.clone()).unwrap_or_default()
    };

    let rounds_played = move || completed_rounds.get().len();

    view! {
        <div class="gameover-container">
            <div class="victory-banner">
                <div class="banner-icon">"🎉 🏆 ♠️"</div>
                <h2>{move || format!("Game Complete! {} Rounds Played", rounds_played())}</h2>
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
                <div class="final-table-scroll">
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
            </div>

            <RecentHistoryView
                game_history=game_history
                on_clear=on_clear_history
                on_delete=on_delete_history
                on_resume=on_resume_game
            />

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
