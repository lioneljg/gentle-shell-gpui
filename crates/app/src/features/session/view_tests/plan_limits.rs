//! The composer's plan-limits card stays open until the user closes it: a
//! frame in which the chip has nothing to show (or the end of a turn) is not
//! a way to close it.

use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px};
use serde_json::json;

use super::super::SessionView;
use super::super::view::RateLimit;
use super::{agents_host, click, drawn};

const CHIP: &str = "plan-limits-chip";
/// Drawn only while the card is open.
const CARD: &str = "plan-limits-card";
const SEE_ALL: &str = "plan-see-all";

/// A tab narrow enough to fold the limit chips, so the plan chip shows the
/// legacy notices' percent.
fn with_chip(cx: &mut TestAppContext) -> (Entity<SessionView>, &mut VisualTestContext) {
    let (view, cx) = agents_host(cx);
    set_limits(&view, true, cx);
    (view, cx)
}

/// Report a usage notice (the chip shows) or take it away (the chip has
/// nothing to show), and draw a frame.
fn set_limits(view: &Entity<SessionView>, shown: bool, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| {
        view.pane_width.set(300.);
        view.extension.rate_limits.clear();
        if shown {
            view.extension.rate_limits.insert(
                "five_hour".into(),
                RateLimit {
                    percent: 42,
                    text: "Claude rate limit warning: 42% used (five_hour)".into(),
                },
            );
        }
        cx.notify();
    });
    cx.run_until_parked();
}

#[gpui::test]
fn the_card_survives_a_frame_without_its_chip(cx: &mut TestAppContext) {
    let (view, cx) = with_chip(cx);
    assert!(drawn(cx, CHIP), "the chip is on the composer");
    assert!(!drawn(cx, CARD));
    click(cx, CHIP);
    assert!(drawn(cx, CARD), "the chip opens its card");

    // The end of a turn brings fresh data: for a frame the chip has none.
    set_limits(&view, false, cx);
    assert!(!drawn(cx, CHIP));
    set_limits(&view, true, cx);
    assert!(drawn(cx, CARD), "the card is still open");
}

#[gpui::test]
fn the_card_survives_the_end_of_a_turn(cx: &mut TestAppContext) {
    let (view, cx) = with_chip(cx);
    click(cx, CHIP);
    assert!(drawn(cx, CARD));
    for event in [
        json!({"type": "agent_start"}),
        json!({"type": "agent_end", "messages": []}),
    ] {
        view.update_in(cx, |view, window, cx| {
            view.handle_batch([pi_rpc::Incoming::Event(event)], window, cx);
        });
        cx.run_until_parked();
    }
    assert!(drawn(cx, CARD), "the card is still open");
}

#[gpui::test]
fn the_user_still_closes_the_card(cx: &mut TestAppContext) {
    let (_view, cx) = with_chip(cx);

    click(cx, CHIP);
    assert!(drawn(cx, CARD));
    click(cx, CHIP);
    assert!(!drawn(cx, CARD), "the chip again closes it");

    click(cx, CHIP);
    assert!(drawn(cx, CARD));
    cx.simulate_click(point(px(2.), px(2.)), Modifiers::none());
    cx.run_until_parked();
    assert!(!drawn(cx, CARD), "a click outside closes it");

    click(cx, CHIP);
    assert!(drawn(cx, CARD));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!drawn(cx, CARD), "Esc closes it");

    click(cx, CHIP);
    click(cx, SEE_ALL);
    assert!(!drawn(cx, CARD), "See all closes it");
}
