use dotenvy::dotenv;
use redis::aio::ConnectionManager;
use redis::Client;
use std::env;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RedisError {
    #[error("redis connection failed: {0}")]
    Connection(#[from] redis::RedisError),

    #[error("env variable not found: {0}")]
    EnvVar(#[from] std::env::VarError),

    #[error(".env not found error : {0}")]
    DotEnvLoad(#[from] dotenvy::Error),
}

pub async fn connect() -> Result<ConnectionManager, RedisError> {
    dotenv()?;

    let redis_url = env::var("SSE_AUTH_REDIS")?;

    let client = Client::open(redis_url)?;
    let manager = ConnectionManager::new(client).await?;
    tracing::info!("[CONFIG]: redis ok");
    Ok(manager)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_conn() {
        let _ = tracing_subscriber::fmt().with_test_writer().try_init();
        let _ = connect().await.unwrap();
    }
}
