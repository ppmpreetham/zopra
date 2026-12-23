use std::marker::PhantomData;

use gpui_kit::{
    AnyWindowHandle, App, AppContext, AsyncApp, IntoElement, Render, Task, Window, WindowHandle,
    WindowOptions,
};

use super::{Signal, use_signal};

/// A `Copy` handle that opens windows from a component, it can open more than one.
pub struct WindowLauncher<F>(Signal<F>);

impl<F> Clone for WindowLauncher<F> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<F> Copy for WindowLauncher<F> {}

impl<F> WindowLauncher<F>
where
    F: Fn() -> WindowOptions + 'static,
{
    /// Opens a window and renders its root view with that window's own GPUI context.
    ///
    /// Await the task for the window's handle, or drop it: the window opens either way.
    pub fn open<R, E>(self, render: R, cx: &mut App) -> Task<anyhow::Result<AnyWindowHandle>>
    where
        R: FnMut(&mut Window, &mut App) -> E + 'static,
        E: IntoElement + 'static,
    {
        let options = (self.0.read(cx))();
        let opened = cx.open_window(options, |_, cx| {
            cx.new(|_| WindowRoot {
                render,
                output: PhantomData::<fn() -> E>,
            })
        });
        opened.into_task(cx)
    }
}

/// What `App::open_window` returns: a `Result` in older gpui-kit versions, a `Task` in newer ones.
trait OpenedWindow {
    fn into_task(self, cx: &mut App) -> Task<anyhow::Result<AnyWindowHandle>>;
}

impl<V: 'static> OpenedWindow for anyhow::Result<WindowHandle<V>> {
    fn into_task(self, _: &mut App) -> Task<anyhow::Result<AnyWindowHandle>> {
        Task::ready(self.map(Into::into))
    }
}

impl<V: 'static> OpenedWindow for Task<anyhow::Result<WindowHandle<V>>> {
    fn into_task(self, cx: &mut App) -> Task<anyhow::Result<AnyWindowHandle>> {
        // Dropping GPUI's task cancels the window, so a detached task owns it.
        let (sender, receiver) = futures::channel::oneshot::channel();
        cx.spawn(async move |_: &mut AsyncApp| {
            _ = sender.send(self.await.map(Into::into));
        })
        .detach();
        cx.spawn(async move |_: &mut AsyncApp| receiver.await?)
    }
}

/// Reusable window launcher for a component. `options` runs on every [`WindowLauncher::open`].
#[track_caller]
pub fn use_window<F>(options: F, window: &mut Window, cx: &mut App) -> WindowLauncher<F>
where
    F: Fn() -> WindowOptions + 'static,
{
    WindowLauncher(use_signal(|| options, window, cx))
}

struct WindowRoot<F, E> {
    render: F,
    output: PhantomData<fn() -> E>,
}

impl<F, E> Render for WindowRoot<F, E>
where
    F: FnMut(&mut Window, &mut App) -> E + 'static,
    E: IntoElement + 'static,
{
    fn render(&mut self, window: &mut Window, cx: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        (self.render)(window, cx)
    }
}
