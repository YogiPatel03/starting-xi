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

    #[test]
    fn describe_formats_name_position_rating() {
        let lamine_yamal = player_with_rating(8.4);
        assert_eq!(describe(&lamine_yamal), "Lamine (RW) - 8.4");
    }

    #[test]
    fn describe_whole_num_rating() {
        let lamine_yamal = player_with_rating(8.0);
        assert_eq!(describe(&lamine_yamal), "Lamine (RW) - 8.0");
    }

    #[test]
    fn describe_two_decimal_round_up() {
        let lamine_yamal = player_with_rating(8.05);
        assert_eq!(describe(&lamine_yamal), "Lamine (RW) - 8.1");
    }

    #[test]
    fn describe_two_decimal_round_down() {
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
}
