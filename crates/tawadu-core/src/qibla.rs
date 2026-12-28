//! Great-circle bearing to the Kaaba (Makkah), in degrees clockwise from true
//! north. Pure trigonometry — no network, no services.

use crate::prayer::Coordinates;

const KAABA: Coordinates = Coordinates {
    latitude: 21.4225_241,
    longitude: 39.8261_818,
};

/// Initial bearing from `from` to the Kaaba, normalised to `[0, 360)`.
pub fn bearing_to_kaaba(from: Coordinates) -> f64 {
    let phi1 = from.latitude.to_radians();
    let phi2 = KAABA.latitude.to_radians();
    let delta_lambda = (KAABA.longitude - from.longitude).to_radians();

    let y = delta_lambda.sin() * phi2.cos();
    let x = phi1.cos() * phi2.sin() - phi1.sin() * phi2.cos() * delta_lambda.cos();

    y.atan2(x).to_degrees().rem_euclid(360.0)
}

/// One of the eight compass points, clockwise from north.
///
/// Language-free on purpose: the app maps each variant to its own localized
/// word in the Fluent catalog, so core never carries UI copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cardinal {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

/// The compass point for a bearing. Each sector spans 45° centred on its
/// point; the bearing is wrapped into `[0, 360)`, so negative and >360 values
/// land in the right sector and the 337.5° boundary belongs to north.
pub fn cardinal_of(bearing: f64) -> Cardinal {
    let index = (((bearing.rem_euclid(360.0) + 22.5) / 45.0).floor() as usize) % 8;
    match index {
        0 => Cardinal::N,
        1 => Cardinal::NE,
        2 => Cardinal::E,
        3 => Cardinal::SE,
        4 => Cardinal::S,
        5 => Cardinal::SW,
        6 => Cardinal::W,
        _ => Cardinal::NW,
    }
}

/// Cardinal direction for a bearing, as a short Latin letter code.
///
/// Kept for existing callers and tests; new UI code maps [`Cardinal`] to a
/// localized catalog key instead of showing this code.
pub fn cardinal(bearing: f64) -> &'static str {
    match cardinal_of(bearing) {
        Cardinal::N => "N",
        Cardinal::NE => "NE",
        Cardinal::E => "E",
        Cardinal::SE => "SE",
        Cardinal::S => "S",
        Cardinal::SW => "SW",
        Cardinal::W => "W",
        Cardinal::NW => "NW",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_bearing(from: Coordinates, expected: f64) {
        let actual = bearing_to_kaaba(from);
        assert!(
            (actual - expected).abs() < 0.01,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn new_york_bearing() {
        assert_bearing(Coordinates::new(40.7128, -74.0059), 58.4818);
    }

    #[test]
    fn london_bearing() {
        assert_bearing(Coordinates::new(51.5074, -0.1278), 118.9872);
    }

    #[test]
    fn sydney_bearing() {
        assert_bearing(Coordinates::new(-33.8688, 151.2093), 277.4996);
    }

    #[test]
    fn bearing_is_due_north_from_due_south() {
        let b = bearing_to_kaaba(Coordinates::new(21.0, KAABA.longitude));
        assert!(!(0.01..=359.99).contains(&b), "expected ~0, got {b}");
    }

    #[test]
    fn bearing_is_due_east_from_due_west() {
        let b = bearing_to_kaaba(Coordinates::new(KAABA.latitude, 39.0));
        assert!(
            (b - 90.0).abs() < 0.5 || (b - 270.0).abs() < 0.5,
            "expected ~90 or ~270, got {b}"
        );
    }

    #[test]
    fn cardinal_directions() {
        assert_eq!(cardinal(0.0), "N");
        assert_eq!(cardinal(90.0), "E");
        assert_eq!(cardinal(180.0), "S");
        assert_eq!(cardinal(270.0), "W");
        assert_eq!(cardinal(45.0), "NE");
    }

    #[test]
    fn cardinal_of_boundaries_and_wrap() {
        // Mid-sector points.
        for (bearing, expected) in [
            (0.0, Cardinal::N),
            (45.0, Cardinal::NE),
            (90.0, Cardinal::E),
            (135.0, Cardinal::SE),
            (180.0, Cardinal::S),
            (225.0, Cardinal::SW),
            (270.0, Cardinal::W),
            (315.0, Cardinal::NW),
        ] {
            assert_eq!(cardinal_of(bearing), expected, "bearing {bearing}");
        }
        // Sector edges: each 22.5° boundary starts the next sector, and the
        // 337.5° edge wraps back to north.
        assert_eq!(cardinal_of(22.4), Cardinal::N);
        assert_eq!(cardinal_of(22.5), Cardinal::NE);
        assert_eq!(cardinal_of(67.5), Cardinal::E);
        assert_eq!(cardinal_of(112.5), Cardinal::SE);
        assert_eq!(cardinal_of(157.5), Cardinal::S);
        assert_eq!(cardinal_of(202.5), Cardinal::SW);
        assert_eq!(cardinal_of(247.5), Cardinal::W);
        assert_eq!(cardinal_of(292.5), Cardinal::NW);
        assert_eq!(cardinal_of(337.4), Cardinal::NW);
        assert_eq!(cardinal_of(337.5), Cardinal::N);
        // Wrapped bearings: > 360 and negatives normalise into the same sectors.
        assert_eq!(cardinal_of(359.9), Cardinal::N);
        assert_eq!(cardinal_of(360.0), Cardinal::N);
        assert_eq!(cardinal_of(382.5), Cardinal::NE);
        assert_eq!(cardinal_of(-22.5), Cardinal::N);
        assert_eq!(cardinal_of(-23.0), Cardinal::NW);
        assert_eq!(cardinal_of(-90.0), Cardinal::W);
    }

    #[test]
    fn cardinal_code_agrees_with_cardinal_of() {
        for (bearing, expected) in [
            (0.0, "N"),
            (45.0, "NE"),
            (90.0, "E"),
            (135.0, "SE"),
            (180.0, "S"),
            (225.0, "SW"),
            (270.0, "W"),
            (315.0, "NW"),
            (-45.0, "NW"),
        ] {
            assert_eq!(cardinal(bearing), expected, "bearing {bearing}");
        }
    }

    #[test]
    fn riyadh_bearing_is_south_west_about_244_degrees() {
        // Verified against the formula for 24.7136, 46.6753: 243.7982°.
        // (The brief's ~246.5° estimate was only indicative; the formula wins.)
        let b = bearing_to_kaaba(Coordinates::new(24.7136, 46.6753));
        assert!((b - 243.8).abs() < 0.5, "expected ~243.8, got {b}");
        assert_eq!(cardinal_of(b), Cardinal::SW);
        assert_eq!(cardinal(b), "SW");
        assert_eq!(b.round() as i64 % 360, 244);
    }
}
