use crate::load::LoadTracker;


#[test]
fn unknown_load_gives_default() {

    let load_tracker = LoadTracker::default();

    assert_eq!(load_tracker.load(1), 0);
}

#[test]
fn acquiring_guard_increment_counter() {
    let load_tracker = LoadTracker::default();

    let _gurad = load_tracker.acquire(1);

    assert_eq!(load_tracker.load(1), 1);
}

#[test]
fn dropping_guard_decrement_counter() {
    let load_tracker = LoadTracker::default();

    let guard = load_tracker.acquire(1);

    assert_eq!(load_tracker.load(1), 1);

    drop(guard);

    assert_eq!(load_tracker.load(1), 0);
}

#[test]
fn multiple_guards() {
    let load_tracker = LoadTracker::default();

    let guard1 = load_tracker.acquire(1);
    let guard2 = load_tracker.acquire(1);
    let guard3 = load_tracker.acquire(2);

    assert_eq!(load_tracker.load(1), 2);
    assert_eq!(load_tracker.load(2), 1);

    drop(guard1);

    assert_eq!(load_tracker.load(1), 1);

    drop(guard2);
    drop(guard3);

    assert_eq!(load_tracker.load(1), 0);
    assert_eq!(load_tracker.load(2), 0);
}