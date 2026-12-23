//! Unit tests for the hooks

//! NOTE: window dependent hooks (`use_state`, `use_event`, signals)
//! are covered by the integration tests in `tests/`.

use gpui_kit::{Context, IntoElement, Render, TestAppContext, Window, div};
use std::{cell::RefCell, rc::Rc};

use super::run_effect;

// #region use_effect
// `run_effect` is a render-pass hook: it exercises the same element-state
// keyed `use_state` a component body runs under, so probe it from a `Render`.
struct EffectProbe {
    dep: u32,
    runs: Rc<RefCell<Vec<u32>>>,
}

impl Render for EffectProbe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let runs = Rc::clone(&self.runs);
        let dep = self.dep;
        run_effect(
            dep,
            move |_window, _cx| runs.borrow_mut().push(dep),
            window,
            cx,
        );
        div()
    }
}

#[gpui_kit::test]
async fn effect_runs_on_mount_and_when_value_dependencies_change(cx: &mut TestAppContext) {
    let runs = Rc::new(RefCell::new(Vec::<u32>::new()));
    let (view, cx) = cx.add_window_view(|_, _| EffectProbe {
        dep: 1,
        runs: Rc::clone(&runs),
    });
    cx.run_until_parked();
    assert_eq!(*runs.borrow(), vec![1]);

    for dependency in [1, 2] {
        cx.cx.update(|cx| {
            view.update(cx, |probe, cx| {
                probe.dep = dependency;
                cx.notify();
            })
        });
        cx.run_until_parked();
    }

    assert_eq!(*runs.borrow(), vec![1, 2]);
}
// #endregion

// #region use_window
struct LauncherProbe(Rc<RefCell<Option<super::WindowLauncher<fn() -> gpui_kit::WindowOptions>>>>);

impl Render for LauncherProbe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let options: fn() -> gpui_kit::WindowOptions = Default::default;
        *self.0.borrow_mut() = Some(super::use_window(options, window, cx));
        div()
    }
}

#[gpui_kit::test]
async fn window_opens_whether_its_task_is_dropped_or_awaited(cx: &mut TestAppContext) {
    let launcher = Rc::new(RefCell::new(None));
    let (_view, cx) = cx.add_window_view(|_, _| LauncherProbe(Rc::clone(&launcher)));
    cx.run_until_parked();
    let launcher = launcher.borrow().unwrap();
    assert_eq!(cx.cx.update(|cx| cx.windows().len()), 1);

    drop(cx.cx.update(|cx| launcher.open(|_, _| div(), cx)));
    cx.run_until_parked();
    assert_eq!(cx.cx.update(|cx| cx.windows().len()), 2);

    let handle = cx.cx.update(|cx| launcher.open(|_, _| div(), cx)).await.unwrap();
    assert!(cx.cx.update(|cx| cx.windows().contains(&handle)));
}
// #endregion
