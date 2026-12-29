// Luu Ly Desktop 2.2. Replays of mouse-wheel and mixed-axis touchpad streams.
use smooth_core::pointer::{Action,Gesture};
#[test]
fn precision_scroll_survives_sign_noise() {
    let mut g = Gesture::default();
    let sum:i32 = (0..8).flat_map(|_|[17,-1]).enumerate()
        .map(|(i,d)|g.feed(i as u64*6,1,"A",Action::Group,true,d,true)).sum();
    assert_eq!(sum,1);
}
#[test]
fn tiny_diagonal_ticks_do_not_capture_full_swipe() {
    let mut g=Gesture::default();
    let mut sum=0;
    for i in 0..8 {
        sum+=g.feed(i*12,1,"A",Action::Group,false,7,true);
        sum+=g.feed(i*12+1,1,"A",Action::Group,true,16,true);
    }
    assert_eq!(sum,1);
}
#[test]
fn quick_mouse_reversal_honours_both_detents() {
    let mut g=Gesture::default();
    assert_eq!(g.feed(0,1,"A",Action::Group,false,120,false),1);
    assert_eq!(g.feed(52,1,"A",Action::Group,false,-120,false),-1);
}
#[test]
fn no_second_action_during_coast_across_another_icon() {
    let mut g=Gesture::default();
    assert_eq!(g.feed(0,1,"A",Action::Group,true,120,true),1);
    assert_eq!(g.feed(80,1,"B",Action::Group,true,160,true),0);
    assert_eq!(g.feed(130,1,"",Action::Volume,false,190,true),0);
    assert_eq!(g.feed(500,1,"B",Action::Group,true,120,true),1);
}
#[test]
fn reverse_volume_after_accumulating_inertia() {
    let mut g=Gesture::default();
    assert_eq!(g.feed(0,1,"",Action::Volume,false,360,true),1);
    assert_eq!(g.feed(30,1,"",Action::Volume,false,-200,true),-1);
}
#[test]
fn small_noise_on_vertical_volume_does_not_cancel_it() {
    let mut g=Gesture::default();
    let sum:i32=(0..11).flat_map(|_|[20,-2]).enumerate()
        .map(|(i,d)|g.feed(i as u64*6,1,"",Action::Volume,false,d,true)).sum();
    assert_eq!(sum,1);
}

use smooth_core::config::Bar;
#[test]
fn disabled_axis_must_not_reset_partial_swipes(){
    let mut b=Bar::default(); b.touchpad=true;
    let mut g=Gesture::default();
    let mut total=0;
    for i in 0..30 {
        total+=g.app(&b,i*12,1,"editor",true,20);
        total+=g.app(&b,i*12+1,1,"editor",false,6);
    }
    assert_eq!(total,1);
    g.reset();
    b.horizontal_apps=false;
    assert_eq!(g.app(&b,1,1,"editor",true,240),0);
}
#[test]
fn ctrl_is_checked_for_every_speaker_packet(){
    let mut b=Bar::default(); b.wheel_guard=true;
    let mut g=Gesture::default();
    for (i,ctrl,delta,want) in [(0,true,80,0),(1,false,80,0),(2,true,40,0),(3,true,80,2),(4,false,120,0)]{
        assert_eq!(g.speaker(&b,i,1,ctrl,false,delta),want);
    }
    assert_eq!(g.speaker(&b,100,1,true,true,240),0);
}
#[test]
fn crossing_a_gap_retains_only_completed_swipe_lock(){
    let mut b=Bar::default(); b.touchpad=true;
    let mut g=Gesture::default();
    assert_eq!(g.app(&b,0,1,"A",true,80),0);
    g.leave();
    assert_eq!(g.app(&b,80,1,"B",true,40),0);
    assert_eq!(g.app(&b,110,1,"B",true,80),1);
    g.leave();
    assert_eq!(g.app(&b,220,1,"C",true,120),0);
    assert_eq!(g.app(&b,500,1,"C",true,-120),-1);
}
#[test]
fn cancellation_is_distinct_from_reordering(){
    let mut b=Bar::default();
    assert!(b.cancel_app_press(2.,12.));
    assert!(!b.cancel_app_press(17.,3.));
    b.reorder=false;
    assert!(b.cancel_app_press(17.,3.));
    b.touchpad=true;
    assert!(!b.cancel_app_press(12.,2.));
    assert!(b.cancel_app_press(14.,2.));
}
#[test]
fn timestamp_wrap_and_extreme_input_are_safe(){
    let mut g=Gesture::default();
    let mut b=Bar::default(); b.scroll_apps=true;
    assert_eq!(g.app(&b,u32::MAX as u64,1,"A",true,240),1);
    assert_eq!(g.app(&b,0,1,"A",true,-120),-1);
    g.reset();
    assert_eq!(g.app(&b,u64::MAX,1,"A",false,i32::MIN),1);
}
#[test]
fn all_delta_partitions_and_long_coasts(){
    for pad in [true,false] {
        for sign in [-1,1] {
            for step in 1..=120 {
                let mut g=Gesture::default();
                let mut b=Bar::default(); b.touchpad=pad;
                let mut sum=0;
                for i in 0..180 {
                    sum+=g.app(&b,i*6,1,"A",true,step*sign);
                }
                assert_eq!(sum,sign);
            }
        }
    }
}
#[test]
fn windows_diagnostic_replay_is_valid() { assert!(smooth_core::pointer::replay_ok()); }
