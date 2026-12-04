use anyhow::{Context, Result};
use std::{env, net::SocketAddr, path::PathBuf};

#[derive(Clone)]
pub struct Config {
    pub listen_addr: SocketAddr,
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: Option<String>,
    pub upload_dir: PathBuf,
    pub public_base_url: String,
    pub marzpay_base_url: String,
    pub marzpay_api_key: Option<String>,
    pub marzpay_api_secret: Option<String>,
    pub marzpay_webhook_secret: Option<String>,
    pub egosms_url: String,
    pub sms_username: Option<String>,
    pub sms_password: Option<String>,
    pub sms_sender_id: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_username: Option<String>,
    pub smtp_password: Option<String>,
    pub smtp_from: Option<String>,
    pub business_name: String,
    pub business_address: String,
    pub business_phone: String,
    pub business_email: String,
    pub business_tin: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let _ = dotenvy::dotenv();
        Ok(Self {
            listen_addr: env::var("LISTEN_ADDR")
                .unwrap_or_else(|_| "127.0.0.1:3000".into())
                .parse()?,
            database_url: env::var("DATABASE_URL").context("DATABASE_URL is required")?,
            redis_url: env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:56379/".into()),
            jwt_secret: optional("JWT_SECRET"),
            upload_dir: env::var("UPLOAD_DIR")
                .unwrap_or_else(|_| "uploads".into())
                .into(),
            public_base_url: env::var("PUBLIC_BASE_URL")
                .unwrap_or_else(|_| "http://localhost:3000".into()),
            marzpay_base_url: env::var("MARZPAY_BASE_URL").unwrap_or_default(),
            marzpay_api_key: optional("MARZPAY_API_KEY"),
            marzpay_api_secret: optional("MARZPAY_API_SECRET"),
            marzpay_webhook_secret: optional("MARZPAY_WEBHOOK_SECRET"),
            egosms_url: env::var("EGOSMS_URL")
                .unwrap_or_else(|_| "https://www.egosms.co/api/v1/json/".into()),
            sms_username: optional("SMS_USERNAME"),
            sms_password: optional("SMS_PASSWORD"),
            sms_sender_id: env::var("SMS_SENDER_ID").unwrap_or_else(|_| "DCPOWER".into()),
            smtp_host: env::var("SMTP_HOST").unwrap_or_else(|_| "smtp.gmail.com".into()),
            smtp_port: env::var("SMTP_PORT")
                .unwrap_or_else(|_| "587".into())
                .parse()
                .context("SMTP_PORT must be a valid port number")?,
            smtp_username: optional("SMTP_USERNAME"),
            smtp_password: optional("SMTP_PASSWORD"),
            smtp_from: optional("SMTP_FROM"),
            business_name: env::var("BUSINESS_NAME").unwrap_or_else(|_| "DC Power UG".into()),
            business_address: env::var("BUSINESS_ADDRESS")
                .unwrap_or_else(|_| "Kampala, Uganda".into()),
            business_phone: env::var("BUSINESS_PHONE").unwrap_or_default(),
            business_email: env::var("BUSINESS_EMAIL").unwrap_or_default(),
            business_tin: optional("BUSINESS_TIN"),
        })
    }
}

fn optional(key: &str) -> Option<String> {
    env::var(key).ok().filter(|value| !value.trim().is_empty())
}
