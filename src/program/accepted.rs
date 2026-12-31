use std::process::ExitStatus;

/// The exit statuses of `--ok-status` that count as success, besides 0. A set of bits, as this is
/// copied together with the other options.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Accepted([u128; 2]);

impl Accepted {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut accepted = Accepted::default();
        for number in text.split(',') {
            let number: u8 = number
                .trim()
                .parse()
                .map_err(|_| "use numbers from 0 to 255, such as 1 or 1,3".to_string())?;
            accepted.0[usize::from(number >> 7)] |= 1 << (number & 127);
        }
        Ok(accepted)
    }

    /// A command that was ended by a signal has no status, and is never accepted.
    pub fn has(self, status: ExitStatus) -> bool {
        let number = status.code().and_then(|code| u8::try_from(code).ok());
        let in_set = |number: u8| self.0[usize::from(number >> 7)] >> (number & 127) & 1 == 1;
        status.success() || number.is_some_and(in_set)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::Accepted;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;

    #[test]
    fn only_the_given_statuses_and_0_are_accepted() {
        let has = |text: &str| {
            let accepted = Accepted::parse(text).unwrap();
            let is_in = |code: &i32| accepted.has(ExitStatus::from_raw(code << 8));
            (0..=255).filter(is_in).collect::<Vec<_>>()
        };
        assert_eq!(has("1"), [0, 1]);
        assert_eq!(has("0, 1,127,128,255"), [0, 1, 127, 128, 255]);
        // Signal 1 is not status 1.
        assert!(!Accepted::parse("1").unwrap().has(ExitStatus::from_raw(1)));
        for wrong in ["", ",", "1,", "-1", "256", "a", "1 2"] {
            assert!(Accepted::parse(wrong).is_err(), "{wrong}");
        }
    }
}
