use log_redactor::redact_token;
fn main() {
  println!("{}", redact_token("req=42 token=secret123"));
}
