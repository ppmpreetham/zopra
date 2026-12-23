use gpui_kit::{App, Entity, Window};
use gpui_kit::component::input::{EditorState, RangeDecoration, RangeDecorationCollection, TextDecoration, TextDecorationCollection};

#[track_caller]
pub fn use_editor(window: &mut Window, cx: &mut App) -> Entity<EditorState> {
    window.use_state(cx, |window, cx| EditorState::new(window, cx))
}

#[track_caller]
pub fn use_editor_ranges(
    window: &mut Window,
    cx: &mut App,
    editor: &Entity<EditorState>,
    decorations: Vec<RangeDecoration>,
) {
    let collection = window.use_state(cx, |_, _| None::<RangeDecorationCollection>);
    let prev_decorations = window.use_state(cx, |_, _| Vec::<RangeDecoration>::new());

    if *prev_decorations.read(cx) == decorations {
        return;
    }
    prev_decorations.update(cx, |prev, _| *prev = decorations.clone());

    let uncreated = collection.update(cx, |collection, cx| match collection {
        Some(collection) => {
            collection.set(decorations, cx);
            None
        }
        None => Some(decorations),
    });
    if let Some(decorations) = uncreated {
        let created = editor.update(cx, |editor, cx| editor.create_range_decorations_collection(decorations, cx));
        collection.update(cx, |collection, _| *collection = Some(created));
    }
}

/// Automatically syncs a list of `TextDecoration`s to the editor.
#[track_caller]
pub fn use_editor_text_styles(
    window: &mut Window,
    cx: &mut App,
    editor: &Entity<EditorState>,
    decorations: Vec<TextDecoration>,
) {
    let collection = window.use_state(cx, |_, _| None::<TextDecorationCollection>);
    let prev_decorations = window.use_state(cx, |_, _| Vec::<TextDecoration>::new());

    if *prev_decorations.read(cx) == decorations {
        return;
    }
    prev_decorations.update(cx, |prev, _| *prev = decorations.clone());

    let uncreated = collection.update(cx, |collection, cx| match collection {
        Some(collection) => {
            collection.set(decorations, cx);
            None
        }
        None => Some(decorations),
    });
    if let Some(decorations) = uncreated {
        let created = editor.update(cx, |editor, cx| editor.create_decorations_collection(decorations, cx));
        collection.update(cx, |collection, _| *collection = Some(created));
    }
}
