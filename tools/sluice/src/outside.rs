//! Handing things to the system, as [`oz_shell::outside`] does; and links only if they are nothing
//! but a link.

pub use oz_shell::outside::{open, show};

/// Opens a web address, and nothing that is not one.
pub fn browse(link: &str) -> bool {
    crate::plain::links(link).first().is_some_and(|l| l == link) && oz_shell::outside::browse(link)
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_web_addresses_are_opened() {
        for bad in ["file:///etc/passwd", "calc.exe", "--help", "https://a.b c", ""] {
            assert!(!super::browse(bad), "{bad}");
        }
    }
}
