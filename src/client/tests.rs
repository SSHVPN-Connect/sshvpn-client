use super::*;

#[test]
fn profile_actions_keep_drafts_and_credentials_separate() {
    let temp = tempfile::tempdir().unwrap();
    let mut client = Client {
        adapters: Default::default(),
        directory: Ok(temp.path().to_owned()),
        profiles: Profiles::default(),
        draft: SavedProfile::default(),
        local_port: "1080".into(),
        password: "in-memory secret".into(),
        tunnel: None,
        active_profile: None,
        disconnecting: None,
        notices: Vec::new(),
        confirming_delete: false,
        editing: true,
        keep_selection_on_insert: None,
    };
    client.draft.connection.server = "first.example".into();
    client.draft.connection.user = "alice".into();
    assert!(client.save_profile().unwrap_err().contains("profile name"));
    client.draft.name = "Home".into();
    client.save_profile().unwrap();
    assert_eq!(
        Client::connection_secret(&client.draft).unwrap(),
        "in-memory secret"
    );
    client.draft.name = "Unsaved rename".into();
    assert!(client.select(None).is_err());
    client.load_selection();
    client.select(None).unwrap();
    assert!(client.password.is_empty());

    client.draft.name = "Office".into();
    client.draft.connection.server = "office.example".into();
    client.draft.connection.user = "bob".into();
    client.set_mode(Mode::Socks5).unwrap();
    client.local_port = "2080".into();
    client.password = "test-only secret".into();
    client.save_profile().unwrap();
    let json = std::fs::read_to_string(temp.path().join("profiles.json")).unwrap();
    assert!(!json.contains("test-only secret") && !json.contains("in-memory secret"));
    let saved = Profiles::load(temp.path()).unwrap();
    assert_eq!(saved.entries.len(), 2);
    assert_eq!(saved.entries[1].connection.socks_port, 2080);
    client.set_mode(Mode::SystemVpn).unwrap();
    assert!(!client.dirty());
    assert!(Profiles::load(temp.path()).unwrap().entries[1].mode == Mode::SystemVpn);
    client.set_mode(Mode::Socks5).unwrap();
    assert_eq!(
        Client::connection_secret(&saved.entries[1]).unwrap(),
        "test-only secret"
    );
    let occupied = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    client.editing = true;
    client.local_port = occupied.local_addr().unwrap().port().to_string();
    client.save_profile().unwrap();
    assert!(client
        .toggle_connection()
        .unwrap_err()
        .contains("Cannot use local address"));
    client.active_profile = Some(ActiveProfile::new(&saved.entries[0], Some(0)));
    assert!(!client.can_edit_profile(0));
    assert!(client.can_edit_profile(1));
    client.draft.name = "Renamed Office".into();
    client.save_profile().unwrap();
    assert_eq!(client.active_profile.as_ref().unwrap().name, "Home");
    assert_eq!(
        Client::connection_secret(&client.draft).unwrap(),
        "test-only secret"
    );
    client.draft.connection.server = "another.example".into();
    client.save_profile().unwrap();
    assert!(client.draft.encrypted_secret.is_none());
    client.delete_profile().unwrap();
    assert_eq!(client.draft.name, "Home");
    let mut editor = client.new_profile_editor();
    assert!(editor.profiles.selected.is_none());
    editor.draft.name = "New profile".into();
    editor.draft.connection.server = "new.example".into();
    editor.draft.connection.user = "new-user".into();
    editor.save_profile().unwrap();
    let saved = Profiles::load(temp.path()).unwrap();
    assert_eq!(saved.selected, Some(0));
    assert_eq!(saved.entries[0].name, "Home");
    assert_eq!(saved.entries[1].name, "New profile");

    let (finish, wait) = std::sync::mpsc::channel();
    client.disconnecting = Some(thread::spawn(move || {
        wait.recv().unwrap();
        Ok(())
    }));
    client.poll_disconnect(false);
    assert!(client.disconnecting.is_some());
    finish.send(()).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while client.disconnecting.is_some() && std::time::Instant::now() < deadline {
        client.poll_disconnect(false);
        thread::yield_now();
    }
    assert!(client.disconnecting.is_none());
}
