//! Apps' commands: the index the `/` picker reads.

use super::*;
use yapfast_discord::commands::CommandIndex;

const GENERAL: &str = "discord:10:11";

/// The command index asked for, if one was.
fn asked(effects: &[Effect]) -> Option<&str> {
    effects.iter().find_map(|effect| match effect {
        Effect::Backend(Command::Discord(DiscordCommand::CommandIndex { room })) => {
            Some(room.as_str())
        }
        _ => None,
    })
}

/// "Test"'s Status Bot, whose /ping takes Use Application Commands, which
/// Alice lacks there, and Notes, which she installed for herself.
fn index() -> Arc<CommandIndex> {
    let server = CommandIndex::parse(
        &serde_json::json!({
            "applications": [{"id": "7", "name": "Status Bot", "icon": "abc", "bot_id": "7", "flags": "0"}],
            "application_commands": [
                {"id": "1", "type": 1, "application_id": "7", "name": "ping", "description": "Pong",
                 "default_member_permissions": null, "version": "1"}],
        }),
        false,
    );
    let own = CommandIndex::parse(
        &serde_json::json!({
            "applications": [{"id": "8", "name": "Notes", "icon": null, "flags": "0"}],
            "application_commands": [
                {"id": "2", "type": 1, "application_id": "8", "name": "note", "description": "Keeps a note",
                 "default_member_permissions": null, "integration_types": [1], "contexts": [0, 1, 2],
                 "version": "1"},
                {"id": "3", "type": 1, "application_id": "8", "name": "notes", "description": "Lists them",
                 "default_member_permissions": null, "integration_types": [1], "contexts": [1, 2],
                 "version": "1"}],
        }),
        true,
    );
    Arc::new(own.merged(&server))
}

#[test]
fn a_slash_asks_for_the_index_once_until_discord_says_it_changed() {
    let mut app = super::discord_server();
    app.dispatch(Action::Navigate(Navigation::Server("discord:10".into())));
    app.dispatch(Action::SelectRoom(GENERAL.into()));
    assert_eq!(app.state.selected.as_deref(), Some(GENERAL));
    assert!(
        app.slash_commands(GENERAL, "").is_empty(),
        "nothing asked yet"
    );
    let effects = app.dispatch(Action::SlashQuery(String::new()));
    assert_eq!(asked(&effects), Some(GENERAL));
    assert!(app.state.app_commands.loading(GENERAL));
    // Typing on while it comes asks nothing more.
    let effects = app.dispatch(Action::SlashQuery("no".into()));
    assert_eq!(asked(&effects), None);
    app.apply(Event::CommandIndex {
        room: GENERAL.into(),
        index: Ok(index()),
    });
    let offered: Vec<_> = app
        .slash_commands(GENERAL, "no")
        .into_iter()
        .map(|command| (command.name, command.app_name))
        .collect();
    // /ping needs Use Application Commands; /notes isn't for servers.
    assert_eq!(offered, [("note".to_owned(), "Notes".to_owned())]);
    assert!(app.slash_commands(GENERAL, "x").is_empty());
    let effects = app.dispatch(Action::SlashQuery(String::new()));
    assert_eq!(asked(&effects), None, "kept");
    // Another server's change keeps it; its own drops it.
    app.apply(Event::CommandIndexChanged {
        guild: Some("20".into()),
    });
    assert!(app.state.app_commands.index(GENERAL).is_some());
    app.apply(Event::CommandIndexChanged {
        guild: Some("10".into()),
    });
    assert!(app.state.app_commands.index(GENERAL).is_none());
    let effects = app.dispatch(Action::SlashQuery(String::new()));
    assert_eq!(asked(&effects), Some(GENERAL));
    app.apply(Event::CommandIndex {
        room: GENERAL.into(),
        index: Err("Discord said no".into()),
    });
    assert_eq!(
        app.state.app_commands.error.as_deref(),
        Some("Discord said no")
    );
}

#[test]
fn a_commands_name_and_a_space_picks_it_and_a_slash_waits_for_the_commands() {
    let mut app = super::discord_server();
    app.dispatch(Action::Navigate(Navigation::Server("discord:10".into())));
    app.dispatch(Action::SelectRoom(GENERAL.into()));
    app.dispatch(Action::SetDraft("/note".into()));
    assert!(app.state.app_commands.loading(GENERAL));
    // Until the commands come, `/note` may be one: Enter sends nothing, and
    // Up is the picker's.
    assert!(app.dispatch(Action::Send).is_empty());
    assert!(app.dispatch(Action::EditLast).is_empty());
    app.apply(Event::CommandIndex {
        room: GENERAL.into(),
        index: Ok(index()),
    });
    // A whole name and a space picks it, as in Discord's client.
    app.dispatch(Action::SetDraft("/note ".into()));
    let draft = app.state.command_draft().expect("/note picked");
    assert_eq!(draft.name, "note");
    assert!(app.dispatch(Action::EditLast).is_empty());
    app.dispatch(Action::CloseCommand(false));
    // A name no command has goes as text.
    app.dispatch(Action::SetDraft("/nothing here".into()));
    assert!(app.state.command_draft().is_none());
    assert_eq!(app.state.slash_query(), None);
    // The start of a name keeps the picker.
    app.dispatch(Action::SetDraft("/no".into()));
    assert_eq!(app.state.slash_query(), Some("no"));
}

/// Two apps the account installed for itself, so usable anywhere: Music,
/// with /play and /skip, and Notes, whose /note has two subcommands.
fn two_apps() -> Arc<CommandIndex> {
    let user = |id: &str, app: &str, name: &str, options: serde_json::Value| {
        serde_json::json!({"id": id, "type": 1, "application_id": app, "name": name,
            "description": format!("{name} it"), "default_member_permissions": null,
            "integration_types": [1], "contexts": [0, 1, 2], "version": "1", "options": options})
    };
    let sub = |name: &str| serde_json::json!({"type": 1, "name": name, "description": name});
    Arc::new(CommandIndex::parse(
        &serde_json::json!({
            "applications": [
                {"id": "7", "name": "Music", "icon": "abc", "flags": "0"},
                {"id": "8", "name": "Notes", "icon": null, "flags": "0"}],
            "application_commands": [
                user("20", "7", "play", serde_json::json!([])),
                user("22", "8", "note", serde_json::json!([sub("add"), sub("list")])),
                user("21", "7", "skip", serde_json::json!([]))],
        }),
        true,
    ))
}

#[test]
fn the_picker_lists_the_commands_run_most_then_each_apps_by_section() {
    let mut app = super::discord_server();
    app.dispatch(Action::Navigate(Navigation::Server("discord:10".into())));
    app.dispatch(Action::SelectRoom(GENERAL.into()));
    app.dispatch(Action::SlashQuery(String::new()));
    app.apply(Event::CommandIndex {
        room: GENERAL.into(),
        index: Ok(two_apps()),
    });
    let listed = |app: &Application| {
        app.command_rows()
            .into_iter()
            .map(|row| (row.heading, row.name, row.frequent))
            .collect::<Vec<_>>()
    };
    let none = None::<String>;
    // Nothing run yet: each app's commands together, under its name.
    assert_eq!(
        listed(&app),
        [
            (Some("Music".into()), "play".into(), false),
            (none.clone(), "skip".into(), false),
            (Some("Notes".into()), "note add".into(), false),
            (none.clone(), "note list".into(), false),
        ]
    );
    // Discord counts /skip and /note list, by id and a subcommand's name.
    let now = crate::clock::now_ms();
    let used = |total| crate::chat::PlaceUses {
        total,
        recent: vec![now],
    };
    app.apply(Event::DiscordEmojis(crate::chat::DiscordEmojis {
        commands: Some(vec![
            ("21".into(), used(9)),
            ("22\u{0}list".into(), used(3)),
            ("999".into(), used(50)),
        ]),
        ..Default::default()
    }));
    let rows = app.command_rows();
    let sections: Vec<_> = Application::command_sections(&rows)
        .into_iter()
        .map(|section| (section.name, section.row))
        .collect();
    assert_eq!(
        sections,
        [
            (FREQUENTLY_USED.to_owned(), 0),
            ("Music".to_owned(), 2),
            ("Notes".to_owned(), 4),
        ]
    );
    assert_eq!(
        listed(&app)[..2],
        [
            (Some(FREQUENTLY_USED.into()), "skip".into(), true),
            (none.clone(), "note list".into(), true),
        ]
    );
    // Picking from Frequently Used picks that command.
    app.dispatch(Action::PickCommand(1));
    assert_eq!(
        app.state.command_draft().map(|d| d.name.as_str()),
        Some("note list")
    );
    app.dispatch(Action::CloseCommand(false));
    // One run here goes first at once.
    app.dispatch(Action::SetDraft("/play ".into()));
    assert_eq!(
        app.state.command_draft().map(|d| d.name.as_str()),
        Some("play")
    );
    app.dispatch(Action::Send);
    app.dispatch(Action::SetDraft("/".into()));
    assert_eq!(
        listed(&app)[..3],
        [
            (Some(FREQUENTLY_USED.into()), "play".into(), true),
            (none.clone(), "skip".into(), true),
            (none.clone(), "note list".into(), true),
        ]
    );
    // Typing narrows them, without sections.
    app.dispatch(Action::SetDraft("/s".into()));
    assert_eq!(listed(&app), [(none, "skip".into(), false)]);
    assert!(Application::command_sections(&app.command_rows()).is_empty());
}
