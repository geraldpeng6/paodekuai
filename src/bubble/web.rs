//! Bubble 游戏 Web API

use super::game::RuleType;
use super::session::GameSession;
use axum::{
    extract::State,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

type SharedSession = Arc<Mutex<Option<GameSession>>>;

/// 创建游戏请求
#[derive(Deserialize)]
pub struct CreateGameRequest {
    pub player_name: String,
    #[serde(default)]
    pub rule_type: RuleType,
}

/// 下注请求
#[derive(Deserialize)]
pub struct BetRequest {
    pub amount: i64,
}

/// API 响应
#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(msg: &str) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(msg.to_string()),
        }
    }
}

/// 启动 Web 服务器
pub async fn start_server() {
    let session: SharedSession = Arc::new(Mutex::new(None));

    let app = Router::new()
        .route("/", get(index_handler))
        .route("/api/game/create", post(create_game))
        .route("/api/game/state", get(get_state))
        .route("/api/game/bet", post(place_bet))
        .route("/api/game/deal", post(deal))
        .route("/api/game/restart", post(restart))
        .with_state(session);

    let addr = "0.0.0.0:3000";
    println!("🎮 Bubble 游戏服务器启动: http://localhost:3000");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

/// 首页
async fn index_handler() -> impl IntoResponse {
    Html(include_str!("../../static/bubble.html"))
}

/// 创建游戏
async fn create_game(
    State(session): State<SharedSession>,
    Json(req): Json<CreateGameRequest>,
) -> impl IntoResponse {
    let names = vec![
        req.player_name.clone(),
        "AI-A".to_string(),
        "AI-B".to_string(),
        "庄家".to_string(),
    ];

    let game = GameSession::new(names, 3, req.rule_type);
    let state = game.get_state();

    *session.lock().await = Some(game);

    Json(ApiResponse::ok(state))
}

/// 获取游戏状态
async fn get_state(State(session): State<SharedSession>) -> impl IntoResponse {
    let guard = session.lock().await;
    match &*guard {
        Some(game) => Json(ApiResponse::ok(game.get_state())),
        None => Json(ApiResponse::err("游戏未创建")),
    }
}

/// 下注
async fn place_bet(
    State(session): State<SharedSession>,
    Json(req): Json<BetRequest>,
) -> impl IntoResponse {
    let mut guard = session.lock().await;
    match &mut *guard {
        Some(game) => {
            // 玩家下注（玩家索引为0）
            if let Err(e) = game.place_bet(0, req.amount) {
                return Json(ApiResponse {
                    success: false,
                    data: None,
                    error: Some(e),
                });
            }
            // AI 自动下注
            game.auto_bet();
            Json(ApiResponse::ok(game.get_state()))
        }
        None => Json(ApiResponse {
            success: false,
            data: None,
            error: Some("游戏未创建".to_string()),
        }),
    }
}

/// 发牌
async fn deal(State(session): State<SharedSession>) -> impl IntoResponse {
    let mut guard = session.lock().await;
    match &mut *guard {
        Some(game) => match game.deal() {
            Ok(_) => Json(ApiResponse::ok(game.get_state())),
            Err(e) => Json(ApiResponse::err(&e)),
        },
        None => Json(ApiResponse::err("游戏未创建")),
    }
}

/// 重新开始
async fn restart(State(session): State<SharedSession>) -> impl IntoResponse {
    let mut guard = session.lock().await;
    match &mut *guard {
        Some(game) => {
            game.restart();
            Json(ApiResponse::ok(game.get_state()))
        }
        None => Json(ApiResponse::err("游戏未创建")),
    }
}
