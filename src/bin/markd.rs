use std::io::Read;
use std::{env, fs::File};

use sqlx::Executor;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let args: Vec<String> = env::args().collect();
    let inserter;

    match File::open(&args[2]) {
        Ok(mut file) => {
            let mut content = String::new();
            file.read_to_string(&mut content).unwrap();
            inserter = content;
        }
        Err(_) => {
            panic!("Could not insert into postgres")
        }
    }

    let pool = PgPoolOptions::new()
        .max_connections(3)
        .connect(
            env::var("DATABASE_URL")
                .expect("Couldn't connect to database.")
                .as_str(),
        )
        .await
        .expect("Couldn't create database pool.");

    let mut tx = pool.begin().await.expect("Couldn't start transaction");
    let query = sqlx::query!(
        "INSERT INTO posts (post_title, post_body) VALUES ($1, $2)",
        args[1],
        inserter
    );

    tx.execute(query).await.expect("Failed to execute query");

    tx.commit().await.expect("Couldn't commit transaction");

    Ok(())
}
