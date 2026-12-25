//! Core game logic and scoring algorithms for Spades / Judgement.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoricalPlayerResult {
    pub name: String,
    pub rank: usize,
    pub total_score: i32,
    pub total_tricks_won: i32,
    pub current_bags: i32,
    pub bag_penalties_count: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameRecord {
    pub id: String,
    pub timestamp: String,
    pub total_rounds: usize,
    pub winner_name: String,
    pub winner_score: i32,
    pub standings: Vec<HistoricalPlayerResult>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub id: usize,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerRoundData {
    pub guess: i32,
    pub won: i32,
    pub score_delta: i32,
    pub bags_delta: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerTotal {
    pub total_score: i32,
    pub current_bags: i32,
    pub total_bags_accumulated: i32,
    pub bag_penalties_count: i32,
    pub total_tricks_won: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundRecord {
    pub round_num: usize, // 1 to 13
    pub cards: usize,     // 1 to 13
    pub dealer_id: usize, // 0-based player index who distributes cards
    pub player_data: Vec<PlayerRoundData>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerStanding {
    pub player_id: usize,
    pub name: String,
    pub total_score: i32,
    pub current_bags: i32,
    pub total_bags_accumulated: i32,
    pub bag_penalties_count: i32,
    pub total_tricks_won: i32,
    pub rank: usize,
}

/// Calculate the score change and bags earned for a single player in a single round.
///
/// Rules:
/// - Exact match (won == guess):
///   - If guess > 0: won * 10
///   - If guess == 0: 0 points
///   - Bags: 0
/// - Overtrick (won > guess):
///   - Score: (guess * 10) + (won - guess)
///   - Bags: won - guess
/// - Undertrick (won < guess):
///   - Score: -(guess * 10) + won
///   - Bags: 0
pub fn calculate_round_result(guess: i32, won: i32) -> (i32, i32) {
    if won == guess {
        if guess == 0 {
            (0, 0)
        } else {
            (won * 10, 0)
        }
    } else if won > guess {
        let overtricks = won - guess;
        let score = (guess * 10) + overtricks;
        let bags = overtricks;
        (score, bags)
    } else {
        // Undertrick (won < guess)
        let score = -(guess * 10) + won;
        (score, 0)
    }
}

/// Calculate the cumulative total score, current active bags, and penalties
/// for a sequence of completed rounds for a single player.
///
/// Each time accumulated bags reach 5 or more:
/// - Deduct 50 points per 5 bags.
/// - Subtract 5 from current active bags (remainder carries forward).
pub fn compute_player_totals(rounds: &[PlayerRoundData]) -> PlayerTotal {
    let mut total_score = 0;
    let mut current_bags = 0;
    let mut total_bags_accumulated = 0;
    let mut bag_penalties_count = 0;
    let mut total_tricks_won = 0;

    for r in rounds {
        total_score += r.score_delta;
        current_bags += r.bags_delta;
        total_bags_accumulated += r.bags_delta;
        total_tricks_won += r.won;

        while current_bags >= 5 {
            total_score -= 50;
            current_bags -= 5;
            bag_penalties_count += 1;
        }
    }

    PlayerTotal {
        total_score,
        current_bags,
        total_bags_accumulated,
        bag_penalties_count,
        total_tricks_won,
    }
}

/// Compute standings for all players based on completed rounds.
pub fn compute_all_standings(players: &[Player], rounds: &[RoundRecord]) -> Vec<PlayerStanding> {
    let mut standings: Vec<PlayerStanding> = players
        .iter()
        .map(|p| {
            let player_history: Vec<PlayerRoundData> = rounds
                .iter()
                .filter_map(|r| r.player_data.get(p.id).cloned())
                .collect();

            let totals = compute_player_totals(&player_history);
            PlayerStanding {
                player_id: p.id,
                name: p.name.clone(),
                total_score: totals.total_score,
                current_bags: totals.current_bags,
                total_bags_accumulated: totals.total_bags_accumulated,
                bag_penalties_count: totals.bag_penalties_count,
                total_tricks_won: totals.total_tricks_won,
                rank: 1,
            }
        })
        .collect();

    // Sort descending by score, tie-break by fewer bag penalties then fewer bags
    standings.sort_by(|a, b| {
        b.total_score
            .cmp(&a.total_score)
            .then_with(|| a.bag_penalties_count.cmp(&b.bag_penalties_count))
            .then_with(|| a.current_bags.cmp(&b.current_bags))
    });

    // Assign 1-based ranks (handling ties properly)
    for i in 0..standings.len() {
        if i == 0 {
            standings[i].rank = 1;
        } else if standings[i].total_score == standings[i - 1].total_score {
            standings[i].rank = standings[i - 1].rank;
        } else {
            standings[i].rank = i + 1;
        }
    }

    standings
}

/// Calculate the 0-based index of the player who distributes cards for a given round.
///
/// Rule:
/// - Round 1 is always distributed by Player 1 (index 0).
/// - Round 2 is distributed by Player 2 (index 1).
/// - Continues sequentially and wraps around when reaching the total number of players.
pub fn get_dealer_index(round_num: usize, num_players: usize) -> usize {
    if num_players == 0 {
        return 0;
    }
    (round_num.saturating_sub(1)) % num_players
}

/// Look up the Player distributing cards for a given round.
pub fn get_dealer<'a>(round_num: usize, players: &'a [Player]) -> Option<&'a Player> {
    if players.is_empty() {
        None
    } else {
        let idx = get_dealer_index(round_num, players.len());
        players.get(idx)
    }
}

/// Calculate the number of cards dealt in a given round.
///
/// - Rounds 1 to 13 (Ascending Phase): 1 to 13 cards dealt.
/// - Rounds 14 to 25 (Descending / Reverse Phase): 12 down to 1 cards dealt.
pub fn get_round_cards(round_num: usize) -> usize {
    if round_num == 0 {
        1
    } else if round_num <= 13 {
        round_num
    } else if round_num <= 25 {
        26 - round_num
    } else {
        1
    }
}

pub const MAX_SAVED_GAMES: usize = 5;
pub const STORAGE_KEY: &str = "spades_game_history_v1";

/// Get current human-readable timestamp (e.g. "Dec 24, 2026, 7:15 PM").
pub fn get_current_timestamp() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        let date = js_sys::Date::new_0();
        let opts = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&opts, &"month".into(), &"short".into());
        let _ = js_sys::Reflect::set(&opts, &"day".into(), &"numeric".into());
        let _ = js_sys::Reflect::set(&opts, &"year".into(), &"numeric".into());
        let _ = js_sys::Reflect::set(&opts, &"hour".into(), &"numeric".into());
        let _ = js_sys::Reflect::set(&opts, &"minute".into(), &"numeric".into());
        String::from(date.to_locale_string("en-US", &opts))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        "Dec 24, 2026, 7:15 PM".to_string()
    }
}

/// Maintain at most the last 5 games, with newest game first.
pub fn update_history_list(mut history: Vec<GameRecord>, new_game: GameRecord) -> Vec<GameRecord> {
    history.insert(0, new_game);
    history.truncate(MAX_SAVED_GAMES);
    history
}

/// Create a serializable GameRecord from players and completed rounds.
pub fn create_game_record(
    players: &[Player],
    rounds: &[RoundRecord],
    total_rounds: usize,
    timestamp: String,
) -> GameRecord {
    let standings = compute_all_standings(players, rounds);
    let winner = standings.first();
    let winner_name = winner.map(|s| s.name.clone()).unwrap_or_else(|| "Unknown".to_string());
    let winner_score = winner.map(|s| s.total_score).unwrap_or(0);

    let player_results: Vec<HistoricalPlayerResult> = standings
        .iter()
        .map(|s| HistoricalPlayerResult {
            name: s.name.clone(),
            rank: s.rank,
            total_score: s.total_score,
            total_tricks_won: s.total_tricks_won,
            current_bags: s.current_bags,
            bag_penalties_count: s.bag_penalties_count,
        })
        .collect();

    GameRecord {
        id: format!("{}-{}", timestamp, rounds.len()),
        timestamp,
        total_rounds: rounds.len().min(total_rounds),
        winner_name,
        winner_score,
        standings: player_results,
    }
}

/// Load the last saved games from localStorage.
pub fn load_game_history() -> Vec<GameRecord> {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            if let Ok(Some(json_str)) = storage.get_item(STORAGE_KEY) {
                if let Ok(records) = serde_json::from_str::<Vec<GameRecord>>(&json_str) {
                    return records;
                }
            }
        }
    }
    Vec::new()
}

/// Save a newly completed game into persistent localStorage, keeping at most the last 5 games.
pub fn save_completed_game(record: GameRecord) -> Vec<GameRecord> {
    let history = load_game_history();
    let updated = update_history_list(history, record);

    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            if let Ok(json_str) = serde_json::to_string(&updated) {
                let _ = storage.set_item(STORAGE_KEY, &json_str);
            }
        }
    }
    updated
}

/// Clear saved game history from localStorage.
pub fn clear_game_history() {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.remove_item(STORAGE_KEY);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exact_guess_positive() {
        let (score, bags) = calculate_round_result(2, 2);
        assert_eq!(score, 20);
        assert_eq!(bags, 0);

        let (score, bags) = calculate_round_result(5, 5);
        assert_eq!(score, 50);
        assert_eq!(bags, 0);
    }

    #[test]
    fn test_nil_exact_guess() {
        let (score, bags) = calculate_round_result(0, 0);
        assert_eq!(score, 0);
        assert_eq!(bags, 0);
    }

    #[test]
    fn test_overtrick_from_nil() {
        let (score, bags) = calculate_round_result(0, 1);
        assert_eq!(score, 1);
        assert_eq!(bags, 1);

        let (score, bags) = calculate_round_result(0, 2);
        assert_eq!(score, 2);
        assert_eq!(bags, 2);
    }

    #[test]
    fn test_overtrick_positive_guess() {
        let (score, bags) = calculate_round_result(2, 3);
        assert_eq!(score, 21);
        assert_eq!(bags, 1);

        let (score, bags) = calculate_round_result(1, 3);
        assert_eq!(score, 12);
        assert_eq!(bags, 2);
    }

    #[test]
    fn test_undertrick() {
        let (score, bags) = calculate_round_result(1, 0);
        assert_eq!(score, -10);
        assert_eq!(bags, 0);

        let (score, bags) = calculate_round_result(3, 1);
        assert_eq!(score, -29);
        assert_eq!(bags, 0);

        let (score, bags) = calculate_round_result(3, 0);
        assert_eq!(score, -30);
        assert_eq!(bags, 0);
    }

    #[test]
    fn test_bag_penalty_accumulation() {
        let mut rounds = Vec::new();
        for _ in 0..4 {
            let (score_delta, bags_delta) = calculate_round_result(1, 2);
            rounds.push(PlayerRoundData {
                guess: 1,
                won: 2,
                score_delta,
                bags_delta,
            });
        }

        let intermediate = compute_player_totals(&rounds);
        assert_eq!(intermediate.total_score, 44);
        assert_eq!(intermediate.current_bags, 4);
        assert_eq!(intermediate.bag_penalties_count, 0);

        let (score_delta, bags_delta) = calculate_round_result(1, 2);
        rounds.push(PlayerRoundData {
            guess: 1,
            won: 2,
            score_delta,
            bags_delta,
        });

        let after_5_bags = compute_player_totals(&rounds);
        assert_eq!(after_5_bags.total_score, 5); // 55 - 50 = 5
        assert_eq!(after_5_bags.current_bags, 0);
        assert_eq!(after_5_bags.bag_penalties_count, 1);
        assert_eq!(after_5_bags.total_bags_accumulated, 5);
        assert_eq!(after_5_bags.total_tricks_won, 10);
    }

    #[test]
    fn test_bag_penalty_carryover() {
        let rounds = vec![
            PlayerRoundData {
                guess: 0,
                won: 4,
                score_delta: 4,
                bags_delta: 4,
            },
            PlayerRoundData {
                guess: 0,
                won: 2,
                score_delta: 2,
                bags_delta: 2,
            },
        ];

        let totals = compute_player_totals(&rounds);
        assert_eq!(totals.total_score, -44);
        assert_eq!(totals.current_bags, 1);
        assert_eq!(totals.bag_penalties_count, 1);
    }

    #[test]
    fn test_standings_ranking() {
        let players = vec![
            Player { id: 0, name: "Alice".to_string() },
            Player { id: 1, name: "Bob".to_string() },
            Player { id: 2, name: "Charlie".to_string() },
        ];

        let rounds = vec![
            RoundRecord {
                round_num: 1,
                cards: 1,
                dealer_id: 0,
                player_data: vec![
                    PlayerRoundData { guess: 1, won: 1, score_delta: 10, bags_delta: 0 },
                    PlayerRoundData { guess: 0, won: 0, score_delta: 0, bags_delta: 0 },
                    PlayerRoundData { guess: 1, won: 0, score_delta: -10, bags_delta: 0 },
                ],
            },
        ];

        let standings = compute_all_standings(&players, &rounds);
        assert_eq!(standings[0].name, "Alice");
        assert_eq!(standings[0].rank, 1);
        assert_eq!(standings[0].total_score, 10);

        assert_eq!(standings[1].name, "Bob");
        assert_eq!(standings[1].rank, 2);
        assert_eq!(standings[1].total_score, 0);

        assert_eq!(standings[2].name, "Charlie");
        assert_eq!(standings[2].rank, 3);
        assert_eq!(standings[2].total_score, -10);
    }

    #[test]
    fn test_dealer_rotation_4_players() {
        // 4 players across 13 rounds
        assert_eq!(get_dealer_index(1, 4), 0);  // Player 1 starts
        assert_eq!(get_dealer_index(2, 4), 1);  // Player 2
        assert_eq!(get_dealer_index(3, 4), 2);  // Player 3
        assert_eq!(get_dealer_index(4, 4), 3);  // Player 4
        assert_eq!(get_dealer_index(5, 4), 0);  // Player 1 wraps
        assert_eq!(get_dealer_index(6, 4), 1);  // Player 2
        assert_eq!(get_dealer_index(7, 4), 2);  // Player 3
        assert_eq!(get_dealer_index(8, 4), 3);  // Player 4
        assert_eq!(get_dealer_index(9, 4), 0);  // Player 1
        assert_eq!(get_dealer_index(10, 4), 1); // Player 2
        assert_eq!(get_dealer_index(11, 4), 2); // Player 3
        assert_eq!(get_dealer_index(12, 4), 3); // Player 4
        assert_eq!(get_dealer_index(13, 4), 0); // Player 1
    }

    #[test]
    fn test_dealer_rotation_various_player_counts() {
        // 2 players
        assert_eq!(get_dealer_index(1, 2), 0);
        assert_eq!(get_dealer_index(2, 2), 1);
        assert_eq!(get_dealer_index(3, 2), 0);
        assert_eq!(get_dealer_index(4, 2), 1);

        // 3 players
        assert_eq!(get_dealer_index(1, 3), 0);
        assert_eq!(get_dealer_index(2, 3), 1);
        assert_eq!(get_dealer_index(3, 3), 2);
        assert_eq!(get_dealer_index(4, 3), 0);

        // 5 players
        assert_eq!(get_dealer_index(1, 5), 0);
        assert_eq!(get_dealer_index(5, 5), 4);
        assert_eq!(get_dealer_index(6, 5), 0);
    }

    #[test]
    fn test_dealer_edge_cases() {
        assert_eq!(get_dealer_index(0, 4), 0);
        assert_eq!(get_dealer_index(1, 0), 0);
    }

    #[test]
    fn test_get_dealer_helper() {
        let players = vec![
            Player { id: 0, name: "Player 1".to_string() },
            Player { id: 1, name: "Player 2".to_string() },
            Player { id: 2, name: "Player 3".to_string() },
            Player { id: 3, name: "Player 4".to_string() },
        ];

        let d1 = get_dealer(1, &players).unwrap();
        assert_eq!(d1.name, "Player 1");

        let d2 = get_dealer(2, &players).unwrap();
        assert_eq!(d2.name, "Player 2");

        let d5 = get_dealer(5, &players).unwrap();
        assert_eq!(d5.name, "Player 1");
    }

    #[test]
    fn test_round_cards_progression() {
        // Ascending rounds 1..=13
        assert_eq!(get_round_cards(1), 1);
        assert_eq!(get_round_cards(5), 5);
        assert_eq!(get_round_cards(12), 12);
        assert_eq!(get_round_cards(13), 13);

        // Descending reverse rounds 14..=25 (12 down to 1)
        assert_eq!(get_round_cards(14), 12);
        assert_eq!(get_round_cards(15), 11);
        assert_eq!(get_round_cards(16), 10);
        assert_eq!(get_round_cards(20), 6);
        assert_eq!(get_round_cards(24), 2);
        assert_eq!(get_round_cards(25), 1);

        // Edge cases
        assert_eq!(get_round_cards(0), 1);
        assert_eq!(get_round_cards(26), 1);
    }

    #[test]
    fn test_dealer_rotation_25_rounds() {
        // Verify dealer rotation across all 25 rounds for 4 players
        // R1: P1 (0), R2: P2 (1), R3: P3 (2), R4: P4 (3), R5: P1 (0)...
        assert_eq!(get_dealer_index(13, 4), 0); // Round 13 is Player 1
        assert_eq!(get_dealer_index(14, 4), 1); // Round 14 is Player 2
        assert_eq!(get_dealer_index(15, 4), 2); // Round 15 is Player 3
        assert_eq!(get_dealer_index(16, 4), 3); // Round 16 is Player 4
        assert_eq!(get_dealer_index(17, 4), 0); // Round 17 is Player 1
        assert_eq!(get_dealer_index(25, 4), 0); // Round 25 is Player 1
    }

    #[test]
    fn test_game_history_truncation_to_5() {
        let mut history = Vec::new();
        for i in 1..=8 {
            let record = GameRecord {
                id: format!("game-{}", i),
                timestamp: format!("Time {}", i),
                total_rounds: 13,
                winner_name: format!("Player {}", i),
                winner_score: i * 50,
                standings: vec![],
            };
            history = update_history_list(history, record);
        }

        // Must retain at most 5 games
        assert_eq!(history.len(), 5);
        // Most recent first: game-8, game-7, game-6, game-5, game-4
        assert_eq!(history[0].id, "game-8");
        assert_eq!(history[4].id, "game-4");
    }

    #[test]
    fn test_create_game_record() {
        let players = vec![
            Player { id: 0, name: "Alice".to_string() },
            Player { id: 1, name: "Bob".to_string() },
        ];
        let rounds = vec![
            RoundRecord {
                round_num: 1,
                cards: 1,
                dealer_id: 0,
                player_data: vec![
                    PlayerRoundData { guess: 1, won: 1, score_delta: 10, bags_delta: 0 },
                    PlayerRoundData { guess: 1, won: 0, score_delta: -10, bags_delta: 0 },
                ],
            },
        ];

        let record = create_game_record(&players, &rounds, 13, "Test Timestamp".to_string());
        assert_eq!(record.winner_name, "Alice");
        assert_eq!(record.winner_score, 10);
        assert_eq!(record.total_rounds, 1);
        assert_eq!(record.standings.len(), 2);
        assert_eq!(record.standings[0].name, "Alice");
        assert_eq!(record.standings[0].rank, 1);
    }
}
