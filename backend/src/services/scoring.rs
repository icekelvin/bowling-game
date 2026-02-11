//! Bowling scoring engine
//!
//! Implements standard 10-pin bowling scoring rules:
//! - 10 frames per game
//! - Each frame has up to 2 rolls (except 10th frame which can have 3)
//! - Strike: 10 pins + next 2 rolls as bonus
//! - Spare: 10 pins + next 1 roll as bonus
//! - Open frame: sum of both rolls

use std::fmt;

/// Error types for scoring operations
#[derive(Debug, Clone, PartialEq)]
pub enum ScoringError {
    InvalidRollValue,
    RollExceedsAvailablePins,
    TooManyRolls,
    GameAlreadyComplete,
}

impl fmt::Display for ScoringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScoringError::InvalidRollValue => write!(f, "Roll value must be between 0 and 10"),
            ScoringError::RollExceedsAvailablePins => {
                write!(f, "Roll cannot exceed available pins in frame")
            }
            ScoringError::TooManyRolls => write!(f, "Cannot add more rolls to this game"),
            ScoringError::GameAlreadyComplete => write!(f, "Game is already complete"),
        }
    }
}

impl std::error::Error for ScoringError {}

/// Represents a single frame in a bowling game
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub rolls: Vec<u8>,
    pub score: Option<u16>,
}

impl Frame {
    pub fn new() -> Self {
        Self {
            rolls: Vec::new(),
            score: None,
        }
    }

    /// Returns true if this frame is a strike (first roll = 10)
    pub fn is_strike(&self) -> bool {
        self.rolls.first() == Some(&10)
    }

    /// Returns true if this frame is a spare (sum of rolls = 10, not a strike)
    pub fn is_spare(&self) -> bool {
        !self.is_strike() && self.rolls.iter().sum::<u8>() == 10
    }

    /// Returns true if the frame is complete
    pub fn is_complete(&self, frame_number: u8) -> bool {
        if frame_number < 10 {
            // Frames 1-9: complete if strike or 2 rolls
            self.is_strike() || self.rolls.len() == 2
        } else {
            // Frame 10: complete if 2 rolls without strike/spare, or 3 rolls with strike/spare
            if self.rolls.len() < 2 {
                return false;
            }
            let first_two: u8 = self.rolls.iter().take(2).sum();
            if first_two >= 10 {
                // Strike or spare earns bonus roll
                self.rolls.len() == 3
            } else {
                // Open frame
                self.rolls.len() == 2
            }
        }
    }

    /// Returns the number of pins knocked down in this frame
    pub fn pins(&self) -> u8 {
        self.rolls.iter().sum()
    }
}

impl Default for Frame {
    fn default() -> Self {
        Self::new()
    }
}

/// Represents the state of a bowling game
#[derive(Debug, Clone, PartialEq)]
pub struct GameState {
    pub frames: Vec<Frame>,
    pub current_frame: usize, // 0-indexed (0 = frame 1)
    pub is_complete: bool,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            frames: vec![Frame::new(); 10],
            current_frame: 0,
            is_complete: false,
        }
    }

    /// Get the current frame (1-indexed for display)
    pub fn current_frame_number(&self) -> u8 {
        (self.current_frame + 1) as u8
    }

    /// Validate and add a roll to the game
    pub fn add_roll(&mut self, pins: u8) -> Result<(), ScoringError> {
        if self.is_complete {
            return Err(ScoringError::GameAlreadyComplete);
        }

        if pins > 10 {
            return Err(ScoringError::InvalidRollValue);
        }

        let frame_number = self.current_frame_number();
        let frame = &mut self.frames[self.current_frame];

        // Validate roll against available pins
        let pins_so_far = frame.rolls.iter().sum::<u8>();

        // Special handling for 10th frame
        if frame_number == 10 {
            if frame.rolls.is_empty() {
                // First roll: must be 0-10
                if pins > 10 {
                    return Err(ScoringError::InvalidRollValue);
                }
            } else if frame.rolls.len() == 1 {
                // Second roll
                if frame.rolls[0] == 10 {
                    // First was strike: second roll can be 0-10
                    if pins > 10 {
                        return Err(ScoringError::InvalidRollValue);
                    }
                } else if frame.rolls[0] + pins > 10 {
                    // Not a strike: second roll limited by remaining pins
                    return Err(ScoringError::RollExceedsAvailablePins);
                }
            } else if frame.rolls.len() == 2 {
                // Third roll (bonus)
                let first_two = frame.rolls[0] + frame.rolls[1];
                if first_two < 10 {
                    return Err(ScoringError::TooManyRolls);
                }
                if frame.rolls[1] == 10 || (frame.rolls[0] != 10 && first_two == 10) {
                    // Second was strike or first two were spare
                    if pins > 10 {
                        return Err(ScoringError::InvalidRollValue);
                    }
                } else {
                    // First two were strike then non-strike
                    if pins > (10 - frame.rolls[1]) {
                        return Err(ScoringError::RollExceedsAvailablePins);
                    }
                }
            } else {
                return Err(ScoringError::TooManyRolls);
            }
        } else {
            // Frames 1-9
            if frame.rolls.is_empty() {
                // First roll
                if pins > 10 {
                    return Err(ScoringError::InvalidRollValue);
                }
            } else {
                // Second roll
                if pins_so_far + pins > 10 {
                    return Err(ScoringError::RollExceedsAvailablePins);
                }
            }
        }

        // Add the roll
        frame.rolls.push(pins);

        // Check if frame is complete and move to next
        if frame.is_complete(frame_number) {
            if self.current_frame < 9 {
                self.current_frame += 1;
            } else {
                self.is_complete = true;
            }
        }

        Ok(())
    }

    /// Calculate the total score for the game
    pub fn calculate_score(&self) -> u16 {
        let all_rolls: Vec<u8> = self.frames.iter().flat_map(|f| f.rolls.clone()).collect();
        calculate_score(&all_rolls)
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

/// Calculate the total score from a sequence of rolls
pub fn calculate_score(rolls: &[u8]) -> u16 {
    let mut score = 0;
    let mut roll_index = 0;

    for _frame in 0..10 {
        if roll_index >= rolls.len() {
            break;
        }

        if is_strike(rolls, roll_index) {
            // Strike: 10 + next 2 rolls
            score += 10 + strike_bonus(rolls, roll_index);
            roll_index += 1;
        } else if is_spare(rolls, roll_index) {
            // Spare: 10 + next 1 roll
            score += 10 + spare_bonus(rolls, roll_index);
            roll_index += 2;
        } else {
            // Open frame
            score += sum_frame(rolls, roll_index);
            roll_index += 2;
        }
    }

    score
}

/// Check if the current roll is a strike
fn is_strike(rolls: &[u8], roll_index: usize) -> bool {
    rolls.get(roll_index) == Some(&10)
}

/// Check if the current frame is a spare
fn is_spare(rolls: &[u8], roll_index: usize) -> bool {
    rolls.get(roll_index).unwrap_or(&0) + rolls.get(roll_index + 1).unwrap_or(&0) == 10
}

/// Get strike bonus (next 2 rolls)
fn strike_bonus(rolls: &[u8], roll_index: usize) -> u16 {
    let next_roll = *rolls.get(roll_index + 1).unwrap_or(&0) as u16;
    let second_next_roll = *rolls.get(roll_index + 2).unwrap_or(&0) as u16;
    next_roll + second_next_roll
}

/// Get spare bonus (next 1 roll)
fn spare_bonus(rolls: &[u8], roll_index: usize) -> u16 {
    *rolls.get(roll_index + 2).unwrap_or(&0) as u16
}

/// Sum the current frame (not a strike or spare)
fn sum_frame(rolls: &[u8], roll_index: usize) -> u16 {
    *rolls.get(roll_index).unwrap_or(&0) as u16 + *rolls.get(roll_index + 1).unwrap_or(&0) as u16
}

/// Calculate frame-by-frame scores
pub fn calculate_frame_scores(rolls: &[u8]) -> Vec<Option<u16>> {
    let mut frame_scores = Vec::new();
    let mut roll_index = 0;
    let mut running_score = 0;

    for frame in 0..10 {
        if roll_index >= rolls.len() {
            frame_scores.push(None);
            continue;
        }

        let frame_score: u16;

        if is_strike(rolls, roll_index) {
            frame_score = 10 + strike_bonus(rolls, roll_index);
            roll_index += 1;
        } else if is_spare(rolls, roll_index) {
            frame_score = 10 + spare_bonus(rolls, roll_index);
            roll_index += 2;
        } else {
            frame_score = sum_frame(rolls, roll_index);
            roll_index += 2;
        }

        // Check if we have all bonus rolls needed
        let has_pending = if frame >= 9 {
            // 10th frame special case
            false
        } else {
            let next_two_available = rolls.len() > roll_index;
            if frame_score > 10 {
                // Strike or spare, need to check bonus rolls
                !next_two_available
            } else {
                false
            }
        };

        if has_pending {
            frame_scores.push(None);
        } else {
            running_score += frame_score;
            frame_scores.push(Some(running_score));
        }
    }

    frame_scores
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to create rolls from a simple array
    fn rolls_from_values(values: &[u8]) -> Vec<u8> {
        values.to_vec()
    }

    #[test]
    fn test_gutter_game() {
        let rolls = vec![0; 20];
        assert_eq!(calculate_score(&rolls), 0);
    }

    #[test]
    fn test_all_ones() {
        let rolls = vec![1; 20];
        assert_eq!(calculate_score(&rolls), 20);
    }

    #[test]
    fn test_single_strike() {
        // Strike in frame 1, then 3 and 4
        let rolls = vec![10, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(calculate_score(&rolls), 24); // 10 + 3 + 4 + 3 + 4 = 24
    }

    #[test]
    fn test_perfect_game() {
        let rolls = vec![10; 12];
        assert_eq!(calculate_score(&rolls), 300);
    }

    #[test]
    fn test_single_spare() {
        // Spare in frame 1 (6, 4), then 5
        let rolls = vec![6, 4, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(calculate_score(&rolls), 20); // 10 + 5 + 5 = 20
    }

    #[test]
    fn test_all_spares() {
        // 10 pairs of 5 and 5 (10th frame gets one more 5)
        let rolls = vec![
            5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5,
        ];
        assert_eq!(calculate_score(&rolls), 150);
    }

    #[test]
    fn test_mixed_game() {
        // Known sequence from example
        let rolls = vec![1, 4, 4, 5, 6, 4, 5, 5, 10, 0, 1, 7, 3, 6, 4, 10, 2, 8, 6];
        assert_eq!(calculate_score(&rolls), 133);
    }

    #[test]
    fn test_ninth_frame_tenth_frame_strike() {
        // Strike in 9th, then strikes in 10th (only 3 rolls in frame 10)
        // Frames 1-8: all open (0,0 each) = 0 points
        // Frame 9: strike = 10 + next 2 rolls (10+10) = 30
        // Frame 10: strike, strike, strike = 30
        // Total = 0 + 30 + 30 = 60
        let rolls: Vec<u8> = vec![
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 8 frames
            10,    // Frame 9 strike
            10, 10, 10, // Frame 10: 3 strikes
        ];
        assert_eq!(calculate_score(&rolls), 60);
    }

    #[test]
    fn test_tenth_frame_spare() {
        // Strike in 9th, then spare in 10th with bonus (only 3 rolls in frame 10)
        // Frames 1-8: all open (0,0 each) = 0 points
        // Frame 9: strike = 10 + next 2 rolls (5+5) = 20
        // Frame 10: 5, 5 (spare), 8 = 18
        // Total = 0 + 20 + 18 = 38
        let rolls: Vec<u8> = vec![
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 8 frames
            10,    // Frame 9 strike
            5, 5, 8, // Frame 10: spare + bonus
        ];
        assert_eq!(calculate_score(&rolls), 38);
    }

    #[test]
    fn test_max_score_is_300() {
        let rolls = vec![10; 12];
        let score = calculate_score(&rolls);
        assert!(score <= 300);
        assert_eq!(score, 300);
    }

    #[test]
    fn test_strike_detection() {
        let frame = Frame {
            rolls: vec![10],
            score: None,
        };
        assert!(frame.is_strike());
        assert!(!frame.is_spare());
    }

    #[test]
    fn test_spare_detection() {
        let frame = Frame {
            rolls: vec![6, 4],
            score: None,
        };
        assert!(!frame.is_strike());
        assert!(frame.is_spare());
    }

    #[test]
    fn test_open_frame() {
        let frame = Frame {
            rolls: vec![4, 3],
            score: None,
        };
        assert!(!frame.is_strike());
        assert!(!frame.is_spare());
        assert_eq!(frame.pins(), 7);
    }

    #[test]
    fn test_game_state_new_game() {
        let game = GameState::new();
        assert_eq!(game.frames.len(), 10);
        assert_eq!(game.current_frame, 0);
        assert!(!game.is_complete);
    }

    #[test]
    fn test_game_state_add_strike() {
        let mut game = GameState::new();
        game.add_roll(10).unwrap();
        assert_eq!(game.current_frame, 1); // Moved to frame 2
        assert_eq!(game.frames[0].rolls, vec![10]);
        assert!(game.frames[0].is_strike());
    }

    #[test]
    fn test_game_state_add_spare() {
        let mut game = GameState::new();
        game.add_roll(6).unwrap();
        game.add_roll(4).unwrap();
        assert_eq!(game.current_frame, 1); // Moved to frame 2
        assert_eq!(game.frames[0].rolls, vec![6, 4]);
        assert!(game.frames[0].is_spare());
    }

    #[test]
    fn test_game_state_open_frame() {
        let mut game = GameState::new();
        game.add_roll(4).unwrap();
        game.add_roll(3).unwrap();
        assert_eq!(game.current_frame, 1); // Moved to frame 2
        assert_eq!(game.frames[0].rolls, vec![4, 3]);
    }

    #[test]
    fn test_game_state_invalid_roll_exceeds_pins() {
        let mut game = GameState::new();
        game.add_roll(6).unwrap();
        let result = game.add_roll(5); // Can't knock down 5, only 4 left
        assert_eq!(result, Err(ScoringError::RollExceedsAvailablePins));
    }

    #[test]
    fn test_game_state_invalid_roll_value() {
        let mut game = GameState::new();
        let result = game.add_roll(11); // Can't knock down more than 10
        assert_eq!(result, Err(ScoringError::InvalidRollValue));
    }

    #[test]
    fn test_game_state_complete_after_ten_frames() {
        let mut game = GameState::new();
        // Add 20 rolls of all ones (complete game)
        for _ in 0..20 {
            game.add_roll(1).unwrap();
        }
        assert!(game.is_complete);
    }

    #[test]
    fn test_game_state_complete_after_perfect_game() {
        let mut game = GameState::new();
        // Add 12 strikes (perfect game)
        for _ in 0..12 {
            game.add_roll(10).unwrap();
        }
        assert!(game.is_complete);
        assert_eq!(game.calculate_score(), 300);
    }

    #[test]
    fn test_game_state_tenth_frame_strike_gets_bonus() {
        let mut game = GameState::new();
        // Fill frames 1-9 with strikes
        for _ in 0..9 {
            game.add_roll(10).unwrap();
        }
        assert_eq!(game.current_frame, 9); // Now in frame 10

        // Roll a strike in frame 10
        game.add_roll(10).unwrap();
        assert!(!game.is_complete); // Should still be incomplete (need bonus rolls)

        // Roll two more strikes
        game.add_roll(10).unwrap();
        game.add_roll(10).unwrap();
        assert!(game.is_complete);
    }

    #[test]
    fn test_game_state_tenth_frame_spare_gets_bonus() {
        let mut game = GameState::new();
        // Fill frames 1-9 with strikes
        for _ in 0..9 {
            game.add_roll(10).unwrap();
        }

        // Roll a spare in frame 10
        game.add_roll(5).unwrap();
        game.add_roll(5).unwrap();
        assert!(!game.is_complete); // Should still be incomplete (need bonus roll)

        // Roll bonus
        game.add_roll(7).unwrap();
        assert!(game.is_complete);
    }

    #[test]
    fn test_game_state_tenth_frame_open_no_bonus() {
        let mut game = GameState::new();
        // Fill frames 1-9 with strikes
        for _ in 0..9 {
            game.add_roll(10).unwrap();
        }

        // Roll an open frame in frame 10
        game.add_roll(5).unwrap();
        game.add_roll(3).unwrap();
        assert!(game.is_complete); // Should be complete (no bonus)
    }

    #[test]
    fn test_cannot_roll_after_complete() {
        let mut game = GameState::new();
        // Complete a game with all ones
        for _ in 0..20 {
            game.add_roll(1).unwrap();
        }
        assert!(game.is_complete);

        let result = game.add_roll(1);
        assert_eq!(result, Err(ScoringError::GameAlreadyComplete));
    }

    #[test]
    fn test_consecutive_strikes() {
        let rolls = vec![10, 10, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        // Frame 1: 10 + 10 + 10 = 30
        // Frame 2: 10 + 10 + 0 = 20
        // Frame 3: 10 + 0 + 0 = 10
        assert_eq!(calculate_score(&rolls), 60);
    }

    #[test]
    fn test_calculate_frame_scores() {
        let rolls = vec![10, 3, 4, 5, 5, 0, 0];
        let scores = calculate_frame_scores(&rolls);
        // Frame 1 (strike): 10 + 3 + 4 = 17
        // Frame 2 (open): 3 + 4 = 7, cumulative = 24
        // Frame 3 (spare): 5 + 5 = 10 + next roll (0) = 10, cumulative = 34
        assert_eq!(scores[0], Some(17));
        assert_eq!(scores[1], Some(24));
        assert_eq!(scores[2], Some(34));
    }
}
