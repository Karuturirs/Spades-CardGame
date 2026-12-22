//! Core game logic and scoring algorithms for Spades / Judgement.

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
}
