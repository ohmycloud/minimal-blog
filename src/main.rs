use std::{env, sync::Arc};

use askama::Template;
use sqlx::{postgres::PgPoolOptions, prelude::FromRow, types::time::Date};
use tokio::net::TcpListener;

use axum::{
    Router,
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
};
use tower_http::services::ServeDir;

#[derive(Debug, Clone, FromRow)]
pub struct Post {
    pub post_title: String,
    pub post_date: Date,
    pub post_body: String,
}

#[derive(Template)]
#[template(path = "../templates/post.html")]
pub struct PostTemplate<'a> {
    pub post_title: &'a str,
    pub post_date: String,
    pub post_body: &'a str,
}

#[derive(Template)]
#[template(path = "../templates/index.html")]
pub struct IndexTemplate<'a> {
    pub index_title: String,
    pub index_links: &'a Vec<(String, String)>,
}

async fn post(
    Path(query_title): Path<String>,
    State(state): State<Arc<Vec<Post>>>,
) -> impl IntoResponse {
    let mut template = PostTemplate {
        post_title: "none",
        post_date: "none".to_string(),
        post_body: "none",
    };

    for i in 0..state.len() {
        if query_title == state[i].post_title {
            template = PostTemplate {
                post_title: &state[i].post_title,
                post_date: state[i].post_date.to_string(),
                post_body: &state[i].post_body,
            };
            break;
        } else {
            continue;
        }
    }

    if &template.post_title == &"none" {
        return (StatusCode::NOT_FOUND, "404 Not Found").into_response();
    }

    // render the template into HTML and return it to the user
    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "500 Internal Server Error",
        )
            .into_response(),
    }
}

async fn index(State(state): State<Arc<Vec<Post>>>) -> impl IntoResponse {
    let s = state.clone();
    let mut plinks: Vec<(String, String)> = Vec::new();

    for i in 0..s.len() {
        plinks.push((s[i].post_date.to_string().clone(), s[i].post_title.clone()));
    }

    let template = IndexTemplate {
        index_title: String::from("My blog"),
        index_links: &plinks,
    };

    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to render template. Error {}", err),
        )
            .into_response(),
    }
}

#[tokio::main]
async fn main() {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(
            env::var("DATABASE_URL")
                .expect("DATABASE_URL must be set.")
                .as_str(),
        )
        .await
        .expect("Couldn't connect to the database");

    let posts = sqlx::query_as::<_, Post>("SELECT post_title, post_date, post_body FROM posts")
        .fetch_all(&pool)
        .await
        .expect("Couldn't fetch posts");

    let state = Arc::new(posts);
    let address = "127.0.0.1:3333";
    println!("listening on: http://{}", address);

    let app = Router::new()
        .route("/", get(index))
        .route("/post/{query_title}", get(post))
        .nest_service("/assets", ServeDir::new("assets"))
        .with_state(state);
    let listener = TcpListener::bind(address).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
