use crate::{KeyBinding, Tool, editor::message::Message, export::ExportBindings};
use iced::{
    Subscription,
    keyboard::{self, Event, Key, Modifiers, key::Named},
};
use strum::VariantArray;

/// Switches to selecting existing edits
pub const SELECT_KEY: char = 'V';

/// Switches to cropping the export
pub const CROP_KEY: char = 'K';

/// Publishes shortcut messages for keyboard events that no widget captured
pub fn subscription(exports: ExportBindings) -> Subscription<Message> {
    keyboard::listen()
        .with(exports)
        .filter_map(|(exports, event)| parse(&event, exports))
}

fn parse(event: &Event, exports: ExportBindings) -> Option<Message> {
    let Some(pressed) = KeyBinding::pressed(event) else {
        return selection(event);
    };
    history(pressed)
        .or_else(|| tool(pressed))
        .or_else(|| exports.action(pressed).map(Message::Export))
}

/// Names the history or tool action that already handles `binding`
pub fn reserved_by(binding: KeyBinding) -> Option<String> {
    let name = match history(binding).or_else(|| tool(binding))? {
        Message::Undo => "undo".to_owned(),
        Message::Redo => "redo".to_owned(),
        Message::SelectTool(tool) => format!("the {tool} tool"),
        Message::SelectionMode => "selection mode".to_owned(),
        Message::CropMode => "crop mode".to_owned(),
        _ => return None,
    };
    Some(name)
}

pub fn history(KeyBinding { key, modifiers }: KeyBinding) -> Option<Message> {
    if modifiers.difference(Modifiers::SHIFT) != Modifiers::CTRL {
        return None;
    }
    match (key, modifiers.shift()) {
        ('z', false) => Some(Message::Undo),
        ('z', true) | ('y', false) => Some(Message::Redo),
        _ => None,
    }
}

pub fn tool(KeyBinding { key, modifiers }: KeyBinding) -> Option<Message> {
    if !modifiers.difference(Modifiers::SHIFT).is_empty() {
        return None;
    }
    if SELECT_KEY.eq_ignore_ascii_case(&key) {
        return Some(Message::SelectionMode);
    }
    if CROP_KEY.eq_ignore_ascii_case(&key) {
        return Some(Message::CropMode);
    }
    Tool::VARIANTS
        .iter()
        .copied()
        .find(|&tool| tool_key(tool).eq_ignore_ascii_case(&key))
        .map(Message::SelectTool)
}

pub const fn tool_key(tool: Tool) -> char {
    match tool {
        Tool::Rectangle => 'R',
        Tool::Ellipse => 'C',
        Tool::Line => 'L',
        Tool::Arrow => 'A',
        Tool::Pencil => 'P',
        Tool::Highlighter => 'H',
        Tool::Text => 'T',
        Tool::Pixelate => 'X',
        Tool::Blur => 'B',
    }
}

const fn selection(event: &Event) -> Option<Message> {
    let Event::KeyPressed {
        key: Key::Named(named),
        modifiers,
        repeat: false,
        ..
    } = event
    else {
        return None;
    };

    if !modifiers.difference(Modifiers::SHIFT).is_empty() {
        return None;
    }

    match named {
        Named::Delete | Named::Backspace => Some(Message::DeleteSelected),
        Named::Enter => Some(Message::ApplyCrop),
        Named::Escape => Some(Message::SelectEdit(None)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ExportAction;
    use claims::{assert_none, assert_some_eq};
    use iced::keyboard::{self, key};
    use rstest::rstest;

    fn press(key: Key, modifiers: Modifiers, repeat: bool) -> Event {
        Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: key::Physical::Code(key::Code::KeyZ),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat,
        }
    }

    fn key_press(character: &str, modifiers: Modifiers, repeat: bool) -> Event {
        press(Key::Character(character.into()), modifiers, repeat)
    }

    fn exports() -> ExportBindings {
        ExportBindings::parse("Ctrl+C", "Ctrl+S", "Ctrl+Shift+C")
    }

    #[rstest]
    #[case("z", Modifiers::CTRL, Message::Undo)]
    #[case("y", Modifiers::CTRL, Message::Redo)]
    fn parses_history(
        #[case] character: &str,
        #[case] modifiers: Modifiers,
        #[case] expected: Message,
    ) {
        let event = key_press(character, modifiers, false);
        assert_some_eq!(parse(&event, exports()), expected);
    }

    #[test]
    fn parses_the_key_shown_in_each_tooltip() {
        let bindings = Tool::VARIANTS
            .iter()
            .map(|&tool| (tool_key(tool), Message::SelectTool(tool)))
            .chain([
                (SELECT_KEY, Message::SelectionMode),
                (CROP_KEY, Message::CropMode),
            ]);

        for (character, expected) in bindings {
            let character = character.to_ascii_lowercase().to_string();
            assert_some_eq!(
                parse(&key_press(&character, Modifiers::empty(), false), exports()),
                expected,
            );
        }
    }

    #[rstest]
    #[case("Z", Modifiers::CTRL | Modifiers::SHIFT, Message::Redo)]
    #[case("R", Modifiers::SHIFT, Message::SelectTool(Tool::Rectangle))]
    fn ignores_character_case(
        #[case] character: &str,
        #[case] modifiers: Modifiers,
        #[case] expected: Message,
    ) {
        assert_some_eq!(
            parse(&key_press(character, modifiers, false), exports()),
            expected,
        );
    }
    #[rstest]
    #[case(Modifiers::CTRL, false)]
    #[case(Modifiers::ALT, false)]
    #[case(Modifiers::LOGO, false)]
    #[case(Modifiers::empty(), true)]
    fn ignores_modified_and_repeated_tool_keys(#[case] modifiers: Modifiers, #[case] repeat: bool) {
        let event = key_press("r", modifiers, repeat);
        assert_none!(parse(&event, exports()));
    }

    #[rstest]
    #[case(Modifiers::empty(), false)]
    #[case(Modifiers::CTRL | Modifiers::ALT, false)]
    #[case(Modifiers::CTRL | Modifiers::LOGO, false)]
    #[case(Modifiers::CTRL, true)]
    fn rejects_invalid_control_keys(#[case] modifiers: Modifiers, #[case] repeat: bool) {
        let event = key_press("z", modifiers, repeat);
        assert_none!(parse(&event, exports()));
    }

    #[rstest]
    #[case("y", Modifiers::CTRL | Modifiers::SHIFT)]
    #[case("s", Modifiers::CTRL | Modifiers::SHIFT)]
    #[case("x", Modifiers::CTRL)]
    fn ignores_unbound_keys(#[case] character: &str, #[case] modifiers: Modifiers) {
        let event = key_press(character, modifiers, false);
        assert_none!(parse(&event, exports()));
    }

    #[rstest]
    #[case(key::Named::Delete, Message::DeleteSelected)]
    #[case(key::Named::Backspace, Message::DeleteSelected)]
    #[case(key::Named::Escape, Message::SelectEdit(None))]
    #[case(key::Named::Enter, Message::ApplyCrop)]
    fn acts_on_the_selection_with_unmodified_keys(
        #[case] named: key::Named,
        #[case] expected: Message,
    ) {
        let key = press(Key::Named(named), Modifiers::empty(), false);
        assert_some_eq!(parse(&key, exports()), expected);

        let modified = press(Key::Named(named), Modifiers::CTRL, false);
        assert_none!(parse(&modified, exports()));
    }

    #[rstest]
    #[case("1", Modifiers::ALT, Some(ExportAction::Copy))]
    #[case("X", Modifiers::CTRL | Modifiers::ALT, Some(ExportAction::Save))]
    #[case("s", Modifiers::LOGO, Some(ExportAction::CopyAndSave))]
    #[case("c", Modifiers::CTRL, None)]
    fn configured_bindings_replace_the_default_exports(
        #[case] character: &str,
        #[case] modifiers: Modifiers,
        #[case] expected: Option<ExportAction>,
    ) {
        let exports = ExportBindings::parse("Alt+1", "ctrl+alt+x", "Super+S");
        assert_eq!(
            parse(&key_press(character, modifiers, false), exports,),
            expected.map(Message::Export),
        );
    }

    #[test]
    fn exports_ignore_repeated_presses() {
        let copy = |repeat| key_press("c", Modifiers::CTRL, repeat);

        assert_some_eq!(
            parse(&copy(false), exports()),
            Message::Export(ExportAction::Copy),
        );
        assert_none!(parse(&copy(true), exports()));
    }
}
