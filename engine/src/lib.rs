pub struct Player {
    pub name: String,
    pub position: String,
    pub rating: f64,
}

pub fn describe(player: &Player) -> String {
    format!(
        "{} ({}) - {:.1}",
        player.name, player.position, player.rating
    )
}

/// Returns the highest rated player. Ties go to the earliest in the squad.
pub fn best_player(squad: &[Player]) -> Option<&Player> {
    let mut best: Option<&Player> = None;
    for player in squad {
        if player.rating.is_nan() {
            continue;
        }
        match best {
            None => {
                best = Some(player);
            }
            Some(b) => {
                if player.rating > b.rating {
                    best = Some(player);
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player_with_rating(rating: f64) -> Player {
        Player {
            name: "Lamine".to_string(),
            position: "RW".to_string(),
            rating,
        }
    }

    fn squad_with_ratings(ratings: &[f64]) -> Vec<Player> {
        let mut squad = Vec::new();
        for num in ratings {
            squad.push(player_with_rating(*num));
        }
        squad
    }

    #[test]
    fn describe_formats_name_position_rating() {
        let lamine_yamal = player_with_rating(8.4);
        assert_eq!(describe(&lamine_yamal), "Lamine (RW) - 8.4");
    }

    #[test]
    fn describe_whole_number_keeps_one_decimal() {
        let lamine_yamal = player_with_rating(8.0);
        assert_eq!(describe(&lamine_yamal), "Lamine (RW) - 8.0");
    }

    #[test]
    fn describe_rounds_up_to_one_decimal() {
        let lamine_yamal = player_with_rating(8.05);
        assert_eq!(describe(&lamine_yamal), "Lamine (RW) - 8.1");
    }

    #[test]
    fn describe_rounds_down_to_one_decimal() {
        let lamine_yamal = player_with_rating(8.04);
        assert_eq!(describe(&lamine_yamal), "Lamine (RW) - 8.0");
    }

    #[test]
    fn describe_binary_float_rounds_8_35_down() {
        let lamine_yamal = player_with_rating(8.35);
        assert_eq!(describe(&lamine_yamal), "Lamine (RW) - 8.3");
    }

    #[test]
    fn describe_does_not_consume_player() {
        let lamine_yamal = player_with_rating(8.0);
        assert_eq!(describe(&lamine_yamal), describe(&lamine_yamal));
    }

    #[test]
    fn best_player_empty_squad_returns_none() {
        let squad = squad_with_ratings(&[]);
        assert!(best_player(&squad).is_none())
    }

    #[test]
    fn best_player_returns_highest_rating() {
        let squad = squad_with_ratings(&[7.1, 8.9, 7.8]);
        let p = best_player(&squad).unwrap();
        assert_eq!(p.rating, 8.9);
    }

    #[test]
    fn best_player_tie_returns_first() {
        let mut squad = squad_with_ratings(&[8.0, 8.0]);
        squad[1].name = "Pedri".to_string();
        let p = best_player(&squad).unwrap();
        assert_eq!(p.name, "Lamine");
    }

    #[test]
    fn best_player_one_player_returns_them() {
        let squad = squad_with_ratings(&[7.1]);
        let p = best_player(&squad).unwrap();
        assert_eq!(p.rating, 7.1);
    }

    #[test]
    fn best_player_nan_second_is_skipped() {
        let squad = squad_with_ratings(&[7.1, f64::NAN]);
        let p = best_player(&squad).unwrap();
        assert_eq!(p.rating, 7.1);
    }

    #[test]
    fn best_player_nan_first_is_skipped() {
        let squad = squad_with_ratings(&[f64::NAN, 7.1]);
        let p = best_player(&squad).unwrap();
        assert_eq!(p.rating, 7.1);
    }

    #[test]
    fn best_player_all_nan_returns_none() {
        let squad = squad_with_ratings(&[f64::NAN, f64::NAN]);
        let p = best_player(&squad);
        assert!(p.is_none());
    }
}
