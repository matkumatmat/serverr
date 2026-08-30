use sea_orm::{Database,DatabaseConnection,ConnectOptions};
use dotenvy::{self, dotenv};
use std::env;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug,Error)]
pub enum ConfigError{
    #[error("database connection failed : {0}")]
    Database(#[from] sea_orm::error::DbErr),
    
    #[error("env variable not found error : {0}")]
    EnvVar(#[from] std::env::VarError),
    
    #[error(".env not found error : {0}")]
    DotEnvLoad(#[from] dotenvy::Error),
    
}

pub async fn connect() -> Result<DatabaseConnection, ConfigError>{
    dotenv()?;
    let db_url = env::var("SSE_AUTH_DB")?;

    let mut opt = ConnectOptions::new(db_url);
    opt.max_connections(200)
        .min_connections(5)
        .connect_timeout(Duration::from_secs(5));

    let db = Database::connect(opt).await?;
    tracing::info!("[CONFIG]: postgres ok");
    Ok(db)
}

#[cfg(test)]
mod tests{
    use super::*;
    
    #[tokio::test]
    async fn test_conn (){
        let _ = tracing_subscriber::fmt().with_test_writer().try_init();
        let _ = connect().await.unwrap();
    }
}