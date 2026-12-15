pub fn redact_token(line: &str) -> String {
  match line.split_once("token=") {
    Some((prefix, _)) => format!("{}token=[REDACTED]", prefix),
    None => line.to_string(),
  }
}
#[cfg(test)]
mod tests {
  use super::*;
  #[tests]
  fn redacts_secret_token() {
    let input = "user=alice token=ghp_998877secret";
    assert_eq!(redact_token(input), "user=alice token=[REDACTED]");
  }
  #[test]
  fn leaves_clean_lines_unchanged() {
    let input = "user=alice status=ok";
    assert_eq!(redact_token(input), "user=alice status=ok");
  }
}
