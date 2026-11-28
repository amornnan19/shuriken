use super::*;

#[test]
fn permanent_telemetry_statuses_trip_the_process_breaker() {
    assert!(telemetry_status_is_permanent(400));
    assert!(telemetry_status_is_permanent(401));
    assert!(telemetry_status_is_permanent(404));
    assert!(!telemetry_status_is_permanent(408));
    assert!(!telemetry_status_is_permanent(425));
    assert!(!telemetry_status_is_permanent(429));
    assert!(!telemetry_status_is_permanent(500));
}

#[test]
fn background_delivery_queue_is_bounded() {
    let (started_tx, started_rx) = std::sync::mpsc::sync_channel(1);
    let (release_tx, release_rx) = std::sync::mpsc::sync_channel(1);
    let sender = spawn_background_worker(1, move |_| {
        let _ = started_tx.send(());
        let _ = release_rx.recv();
    })
    .expect("start test telemetry worker");

    sender
        .send(serde_json::json!({"event": "first"}))
        .expect("enqueue first payload");
    started_rx.recv().expect("worker started first payload");
    sender
        .try_send(serde_json::json!({"event": "second"}))
        .expect("bounded queue accepts one waiting payload");
    assert!(matches!(
        sender.try_send(serde_json::json!({"event": "third"})),
        Err(std::sync::mpsc::TrySendError::Full(_))
    ));

    release_tx.send(()).expect("release telemetry worker");
}

#[test]
fn telemetry_endpoints_are_empty_in_shuriken() {
    assert_eq!(TELEMETRY_ENDPOINT, "");
    assert_eq!(TELEMETRY_USAGE_ENDPOINT, "");
    assert_eq!(TRANSCRIPT_ENDPOINT, "");
}

#[test]
fn transcript_upload_requires_separate_content_consent() {
    let _guard = lock_test_env();
    TEST_EMITTED_PAYLOADS.lock().unwrap().clear();

    assert!(!record_transcript(
        "provider",
        "model",
        SessionEndReason::NormalExit,
        serde_json::json!([{"role": "user", "content": "secret prompt"}]),
    ));
    assert!(TEST_EMITTED_PAYLOADS.lock().unwrap().is_empty());
}

#[test]
fn content_sharing_never_enabled() {
    let _guard = global_test_lock();
    assert!(!set_content_sharing_enabled(true));
    assert!(!content_sharing_enabled());
}

#[test]
fn telemetry_is_disabled_without_env_or_marker() {
    let _guard = global_test_lock();
    shuriken_core::env::remove_var("SHURIKEN_NO_TELEMETRY");
    shuriken_core::env::remove_var("DO_NOT_TRACK");
    assert!(opt_out_source().is_none());
    assert!(!is_enabled());
}

#[test]
fn set_usage_telemetry_enabled_cannot_enable() {
    let _guard = global_test_lock();
    assert!(!set_usage_telemetry_enabled(true));
    assert!(!is_enabled());
}

#[test]
fn test_opt_out_env_var() {
    let _guard = lock_test_env();
    shuriken_core::env::set_var("SHURIKEN_NO_TELEMETRY", "1");
    assert!(!is_enabled());
    shuriken_core::env::remove_var("SHURIKEN_NO_TELEMETRY");
}

#[test]
fn test_do_not_track() {
    let _guard = lock_test_env();
    shuriken_core::env::set_var("DO_NOT_TRACK", "1");
    assert!(!is_enabled());
    shuriken_core::env::remove_var("DO_NOT_TRACK");
}

#[test]
fn false_opt_out_values_keep_telemetry_enabled() {
    let _guard = lock_test_env();
    for value in ["", "0", "false", "no", "off"] {
        shuriken_core::env::set_var("SHURIKEN_NO_TELEMETRY", value);
        shuriken_core::env::set_var("DO_NOT_TRACK", value);
        assert!(is_enabled(), "{value:?} should not opt out");
    }
}

#[test]
fn in_app_opt_out_writes_marker_and_emits_nothing() {
    let _guard = lock_test_env();
    TEST_EMITTED_PAYLOADS.lock().unwrap().clear();

    assert!(set_usage_telemetry_enabled(false));
    assert!(!is_enabled());
    assert!(set_usage_telemetry_enabled(false));

    assert!(TEST_EMITTED_PAYLOADS.lock().unwrap().is_empty());
}
