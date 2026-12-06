//! End-to-end acceptance for admin-authored profile quests.

#![cfg(feature = "backend")]

mod common;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use tower::ServiceExt;

async fn request(
    app: &axum::Router,
    method: Method,
    uri: String,
    init_data: &str,
    admin: bool,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("X-Telegram-Init-Data", init_data);
    if admin {
        builder = builder.header(
            "X-Admin-Token",
            woody_weed_bot::api::auth::generate_admin_token("test_password", "dummy_test_token"),
        );
    }
    let body = if let Some(value) = body {
        builder = builder.header("content-type", "application/json");
        Body::from(value.to_string())
    } else {
        Body::empty()
    };
    let response = app
        .clone()
        .oneshot(builder.body(body).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

#[tokio::test]
#[ignore = "needs a throwaway DATABASE_URL"]
async fn a_gated_quest_demands_its_own_word_before_any_stage_and_shows_both_languages() {
    let Some((app, db)) = common::make_app_with_db().await else {
        eprintln!("DATABASE_URL not set — skipping");
        return;
    };
    let admin_init = common::make_init_data(42, "dummy_test_token");
    let player_id = 991_081_001_i64;
    let player_init = common::make_init_data(player_id, "dummy_test_token");
    let second_id = 991_081_002_i64;
    let second_init = common::make_init_data(second_id, "dummy_test_token");
    for id in [player_id, second_id] {
        for table in ["profile_quest_entries", "profile_quest_progress"] {
            db.orm
                .execute(sea_orm::Statement::from_sql_and_values(
                    sea_orm::DbBackend::Postgres,
                    format!("DELETE FROM {table} WHERE telegram_id=$1"),
                    [id.into()],
                ))
                .await
                .expect("reset player");
        }
    }

    let (status, created) = request(
        &app,
        Method::POST,
        "/api/profile-quests/admin".into(),
        &admin_init,
        true,
        Some(json!({
            "title": "Закрытый квест",
            "title_en": "Gated quest",
            "description": "Вход по слову",
            "description_en": "Enter by word",
            "image_url": "",
            "is_published": true,
            "unlock_code_word": "SESAME"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let quest_id = created["id"].as_i64().expect("quest id");

    let (status, value) = request(
        &app,
        Method::POST,
        format!("/api/profile-quests/admin/{quest_id}/stages"),
        &admin_init,
        true,
        Some(
            json!({"title": "Внутри", "title_en": "Inside", "body": "Текст", "body_en": "Text",
                    "image_url": "", "code_word": "ALPHA", "is_active": true}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");

    // The gate hides itself from nobody, but the stages and the next-stage
    // pointer stay hidden until the word is typed.
    let (_, list) = request(
        &app,
        Method::GET,
        "/api/profile-quests".into(),
        &player_init,
        false,
        None,
    )
    .await;
    let quest = list["active"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == quest_id)
        .expect("gated quest still listed");
    assert_eq!(quest["locked"], true, "guest has not entered: {quest}");
    assert_eq!(quest["next_stage_order"], serde_json::Value::Null);
    assert!(quest["stages"].as_array().unwrap().is_empty());
    assert_eq!(
        quest["title_en"], "Gated quest",
        "EN fields travel to the guest"
    );

    // The stage's own word cannot be used to tunnel past the quest gate.
    let (status, _) = request(
        &app,
        Method::POST,
        format!("/api/profile-quests/{quest_id}/unlock"),
        &player_init,
        false,
        Some(json!({"code_word":"ALPHA"})),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "stage unlock must sit behind the gate"
    );

    let (_, wrong) = request(
        &app,
        Method::POST,
        format!("/api/profile-quests/{quest_id}/enter"),
        &player_init,
        false,
        Some(json!({"code_word":"open-sesame"})),
    )
    .await;
    assert_eq!(wrong["success"], false, "wrong gate word: {wrong}");

    let (_, entered) = request(
        &app,
        Method::POST,
        format!("/api/profile-quests/{quest_id}/enter"),
        &player_init,
        false,
        Some(json!({"code_word":"  sesame "})),
    )
    .await;
    assert_eq!(entered["success"], true, "normalised word opens: {entered}");

    let (_, list) = request(
        &app,
        Method::GET,
        "/api/profile-quests".into(),
        &player_init,
        false,
        None,
    )
    .await;
    let quest = list["active"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == quest_id)
        .unwrap();
    assert_eq!(quest["locked"], false, "entered guest sees the quest open");
    assert_eq!(quest["next_stage_order"], 1);

    let (_, unlocked) = request(
        &app,
        Method::POST,
        format!("/api/profile-quests/{quest_id}/unlock"),
        &player_init,
        false,
        Some(json!({"code_word":"alpha"})),
    )
    .await;
    assert_eq!(unlocked["success"], true, "{unlocked}");
    let (_, list) = request(
        &app,
        Method::GET,
        "/api/profile-quests".into(),
        &player_init,
        false,
        None,
    )
    .await;
    // Its only stage is done, so the quest has moved to the archive.
    let quest = list["completed"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == quest_id)
        .expect("completed quest");
    assert_eq!(
        quest["stages"][0]["title_en"], "Inside",
        "stage EN round-trips"
    );

    // Removing the gate opens the quest to everyone, instantly.
    let (status, _) = request(
        &app,
        Method::PUT,
        format!("/api/profile-quests/admin/{quest_id}"),
        &admin_init,
        true,
        Some(json!({"clear_unlock_code": true})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, list) = request(
        &app,
        Method::GET,
        "/api/profile-quests".into(),
        &second_init,
        false,
        None,
    )
    .await;
    let quest = list["active"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == quest_id)
        .expect("ungated quest still listed");
    assert_eq!(quest["locked"], false, "gate removed: {quest}");
    assert_eq!(
        quest["next_stage_order"], 1,
        "stages reachable without entering"
    );
}

#[tokio::test]
#[ignore = "needs a throwaway DATABASE_URL"]
async fn stages_unlock_in_order_and_completed_quest_survives_unpublishing() {
    let Some((app, db)) = common::make_app_with_db().await else {
        eprintln!("DATABASE_URL not set — skipping");
        return;
    };
    let admin_init = common::make_init_data(42, "dummy_test_token");
    let player_id = 991_080_001_i64;
    let player_init = common::make_init_data(player_id, "dummy_test_token");
    db.orm
        .execute(sea_orm::Statement::from_sql_and_values(
            sea_orm::DbBackend::Postgres,
            "DELETE FROM profile_quest_progress WHERE telegram_id=$1",
            [player_id.into()],
        ))
        .await
        .expect("reset player");

    let (status, created) = request(
        &app,
        Method::POST,
        "/api/profile-quests/admin".into(),
        &admin_init,
        true,
        Some(json!({
            "title": "Integration memory quest",
            "description": "Two stages",
            "image_url": "",
            "is_published": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let quest_id = created["id"].as_i64().expect("quest id");

    for (title, word) in [("First", "ALPHA"), ("Second", "BETA")] {
        let (status, value) = request(
            &app,
            Method::POST,
            format!("/api/profile-quests/admin/{quest_id}/stages"),
            &admin_init,
            true,
            Some(json!({"title": title, "body": title, "image_url": "", "code_word": word, "is_active": true})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{value}");
    }

    let (_, first_list) = request(
        &app,
        Method::GET,
        "/api/profile-quests".into(),
        &player_init,
        false,
        None,
    )
    .await;
    let quest = first_list["active"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == quest_id)
        .expect("active quest");
    assert_eq!(
        quest["stages"].as_array().unwrap().len(),
        0,
        "locked first stage leaked"
    );
    assert_eq!(quest["next_stage_order"], 1);

    let (_, wrong) = request(
        &app,
        Method::POST,
        format!("/api/profile-quests/{quest_id}/unlock"),
        &player_init,
        false,
        Some(json!({"code_word":"BETA"})),
    )
    .await;
    assert_eq!(
        wrong["success"], false,
        "second word skipped ahead: {wrong}"
    );

    let (_, still_locked) = request(
        &app,
        Method::GET,
        "/api/profile-quests".into(),
        &player_init,
        false,
        None,
    )
    .await;
    let quest = still_locked["active"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == quest_id)
        .unwrap();
    assert!(quest["stages"].as_array().unwrap().is_empty());

    let (_, unlocked) = request(
        &app,
        Method::POST,
        format!("/api/profile-quests/{quest_id}/unlock"),
        &player_init,
        false,
        Some(json!({"code_word":" alpha "})),
    )
    .await;
    assert_eq!(unlocked["success"], true, "{unlocked}");
    let (_, midway) = request(
        &app,
        Method::GET,
        "/api/profile-quests".into(),
        &player_init,
        false,
        None,
    )
    .await;
    let quest = midway["active"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == quest_id)
        .unwrap();
    assert_eq!(quest["stages"].as_array().unwrap().len(), 1);
    assert_eq!(quest["stages"][0]["title"], "First");
    assert_eq!(quest["next_stage_order"], 2);

    let (_, unlocked) = request(
        &app,
        Method::POST,
        format!("/api/profile-quests/{quest_id}/unlock"),
        &player_init,
        false,
        Some(json!({"code_word":"beta"})),
    )
    .await;
    assert_eq!(unlocked["success"], true, "{unlocked}");

    request(
        &app,
        Method::PUT,
        format!("/api/profile-quests/admin/{quest_id}"),
        &admin_init,
        true,
        Some(json!({"is_published":false})),
    )
    .await;
    let (_, archive) = request(
        &app,
        Method::GET,
        "/api/profile-quests".into(),
        &player_init,
        false,
        None,
    )
    .await;
    let memory = archive["completed"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == quest_id)
        .expect("completed quest must remain after unpublishing");
    assert_eq!(memory["stages"].as_array().unwrap().len(), 2);
}
