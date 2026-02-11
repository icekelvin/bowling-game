//! Demo data seeder for bowling games
//!
//! Run with: cargo run --bin seed

use chrono::Utc;
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    let count = if args.len() > 1 {
        args[1].parse::<usize>().unwrap_or(20)
    } else {
        20
    };

    println!("Seeding {} demo games...", count);

    // Connect to database
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://bowling.db".to_string());

    let pool = sqlx::SqlitePool::connect(&database_url).await?;

    // Initialize schema
    let repo = bowling_game_backend::repository::Repository::new(pool.clone());
    repo.init_schema().await?;

    // Generate demo games
    let mut rng = rand::thread_rng();

    for i in 0..count {
        // Generate a random game score between 50 and 250
        let target_score = 50 + (rng.gen::<u32>() % 201);
        let rolls = generate_rolls_for_score(target_score, &mut rng);

        // Create game
        let game = repo.create_game().await?;

        // Add rolls
        let mut frame_num = 1i64;
        let mut roll_num = 1i64;

        for pins in rolls {
            repo.create_roll(bowling_game_backend::repository::NewRoll {
                game_id: game.id.clone(),
                frame_number: frame_num,
                roll_number: roll_num,
                pins_knocked: pins as i64,
                created_at: Utc::now(),
            })
            .await?;

            roll_num += 1;

            // Move to next frame if needed
            if frame_num < 10 {
                if pins == 10 || roll_num > 2 {
                    frame_num += 1;
                    roll_num = 1;
                }
            } else {
                // 10th frame special handling
                if roll_num > 3 {
                    break;
                }
            }
        }

        // Calculate final score
        use bowling_game_backend::calculate_score;
        let all_rolls = repo.get_rolls_by_game(&game.id).await?;
        let roll_values: Vec<u8> = all_rolls.iter().map(|r| r.pins_knocked as u8).collect();
        let final_score = calculate_score(&roll_values) as i64;

        // Mark game complete
        repo.update_game_completion(
            &game.id,
            bowling_game_backend::repository::UpdateGameCompletion {
                completed_at: Utc::now(),
                final_score,
                is_complete: true,
            },
        )
        .await?;

        if (i + 1) % 10 == 0 {
            println!("Seeded {} games...", i + 1);
        }
    }

    println!("Done! Seeded {} demo games.", count);

    Ok(())
}

use rand::Rng;

fn generate_rolls_for_score(target_score: u32, rng: &mut impl Rng) -> Vec<u8> {
    let mut rolls = Vec::new();
    let mut current_score = 0;
    let mut frame = 0;

    while frame < 10 && current_score < target_score {
        let remaining = target_score - current_score;
        let frame_score = if remaining > 30 {
            // Can aim for strike or spare
            if rng.gen::<bool>() {
                10 // Strike
            } else {
                // Random roll for spare attempt
                let first = rng.gen_range(5..=10);
                if first == 10 {
                    10
                } else {
                    let second = rng.gen_range(0..=(10 - first));
                    first + second
                }
            }
        } else {
            // Lower scoring frame
            let first = rng.gen_range(0..=(remaining as u8).min(10));
            if first == 10 {
                10
            } else {
                let second = rng.gen_range(0..=(10 - first));
                first + second
            }
        };

        // Add rolls based on frame score
        if frame_score >= 10 && frame < 9 {
            rolls.push(10); // Strike
        } else if frame_score >= 10 {
            // 10th frame with bonus
            rolls.push(10);
            rolls.push(rng.gen_range(0..=10));
            rolls.push(rng.gen_range(0..=10));
        } else {
            let first = (frame_score / 2) as u8;
            let second = (frame_score as u32 - first as u32) as u8;
            rolls.push(first);
            rolls.push(second);
        }

        current_score += frame_score as u32;
        frame += 1;
    }

    // Fill remaining frames with low scores
    while frame < 10 {
        let first = rng.gen_range(0..=5);
        let second = rng.gen_range(0..=(5 - first));
        rolls.push(first);
        rolls.push(second);
        frame += 1;
    }

    // Ensure we have enough rolls
    while rolls.len() < 20 {
        rolls.push(0);
    }

    rolls.truncate(20); // Max rolls for non-strike/spare game

    rolls
}
