use {
    hmac::{Hmac, Mac},
    sha2::Sha256,
};

type HmacSha256 = Hmac<Sha256>;

pub fn generate_signature(
    secret: &str,
    timestamp: &str,
    api_key: &str,
    recv_window: &str,
    query: &str,
) -> String {
    let payload =
        format!(
            "{}{}{}{}", 
            timestamp, 
            api_key, 
            recv_window, 
            query
    );

    let mut mac = HmacSha256::new_from_slice(
        secret.as_bytes()
    ).expect(
        "HMAC key error"
    );

    mac.update(
        payload.as_bytes()
    );
    hex::encode(
        mac.finalize()
            .into_bytes()
    )
}
