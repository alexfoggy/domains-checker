use laravel::console::command;
use laravel::model::create;

use crate::models::DomainToCheck;

/// Write every four letter .ai test domain to the check queue.
#[command("domains:write-test")]
async fn write_test() -> laravel::Result<()> {
    for a in b'a'..=b'z' {
        for b in b'a'..=b'z' {
            for c in b'a'..=b'z' {
                for d in b'a'..=b'z' {
                    create!(DomainToCheck {
                        domain: candidate(a, b, c, d),
                        status: 0,
                        tag: None
                    })
                    .await?;
                }
            }
        }
    }
    Ok(())
}

fn candidate(a: u8, b: u8, c: u8, d: u8) -> String {
    format!("{}{}{}{}.ai", a as char, b as char, c as char, d as char)
}

#[cfg(test)]
mod tests {
    use super::candidate;

    #[test]
    fn covers_four_letter_range() {
        assert_eq!(candidate(b'a', b'a', b'a', b'a'), "aaaa.ai");
        assert_eq!(candidate(b'z', b'z', b'z', b'z'), "zzzz.ai");
    }
}
