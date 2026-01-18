use sha2::{Digest, Sha256};

pub fn refresh_token_hash(refresh_token: &str) -> String {
    let mut h = Sha256::new();
    h.update(refresh_token.as_bytes());
    hex::encode(h.finalize())
}
