use super::*;

fn n(name: &str, comps: Value, children: Vec<Value>) -> Value { json!({"name": name, "active": true, "comps": comps, "children": children}) }
fn txt(name: &str) -> Value { n(name, json!([{"type": "TextMeshProUGUI", "enabled": true, "m_text": ""}]), vec![]) }
/// MailboxUI's nodes that this file works with.
fn screen() -> Node {
    let btn = || json!([{"type": "Button", "enabled": true}]);
    let template = |name: &str, open: &str| n(name, json!([]), vec![txt("Description"), txt("Date"), n("PanelButton", btn(), vec![]),
        n("MailActionContainer", json!([]), vec![
            n("OpenButtonContainer", json!([]), vec![n(open, json!([]), vec![n("OpenBtn", btn(), vec![])]), n("NewPip", json!([]), vec![])]),
            n("BinBtn", btn(), vec![])])]);
    let content = n("Content", json!([]), vec![template("LetterTemplate_Gift", "Open"), template("LetterTemplate_Generic", "Open"), template("LetterTemplate_PatchNotes", "View")]);
    let list = n("ScrollGroup", json!([]), vec![n("Viewport", json!([]), vec![content, n("NoMailItem", json!([]), vec![])])]);
    let bin = n("BinToggle", json!([]), vec![n("DisabledBackground", json!([]), vec![]), n("SelectedBackground", json!([]), vec![])]);
    let container = n("Container", json!([]), vec![list, bin, n("BinToggleInfoPopup", json!([]), vec![]), n("CodeRedeemButton", json!([]), vec![])]);
    Node::from_json(&n("", json!([]), vec![n("Canvas", json!([]), vec![n("Mailbox", json!([]), vec![container])])]))
}
fn root(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rrbtd6-mailbox-ui-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("ui/runtime")).unwrap();
    std::fs::create_dir_all(dir.join("ui/prefabs")).unwrap();
    dir
}
fn letters() -> Vec<Letter> {
    mailbox::parse(json!({"letters": [
        {"id": "hello", "date": "2027-02-03", "title": "Easy", "text": "Hello", "link": {"url": "https://example.com/a"}},
        {"id": "notes", "date": "2027-02-01", "title": "RustTD6 1.0", "text": "New", "kind": "patch_notes"}
    ]}).to_string().as_bytes()).unwrap().letters
}

#[test]
fn rows_pips_and_bins() {
    let dir = root("rows");
    let path = format!("{CONTENT}/LetterTemplate_PatchNotes/{PIP}");
    std::fs::write(dir.join("ui/runtime/MailboxUI.json"), json!({"animators": [{"path": path, "controller": "GlobalPipAnimation", "clips": []}]}).to_string()).unwrap();
    let mut node = screen();
    let mut inbox = Inbox::new(&dir, &mut node);
    let on = |node: &Node, path: &str| node.active_node(path).is_some();
    assert!(on(&node, EMPTY) && !on(&node, &format!("{BASE}/CodeRedeemButton")));
    assert!(node.find(CONTENT).unwrap().children.is_empty());
    let l = letters();
    inbox.show(&mut node, vec![(l[0].clone(), true), (l[1].clone(), false)], 0.0);
    assert!(!on(&node, EMPTY));
    let text = |node: &Node, p: &str| node.find(&format!("{CONTENT}/{p}")).unwrap().txt.clone().unwrap();
    let title = text(&node, "Letter0/Description");
    assert_eq!((title.text.as_str(), title.as_is), ("Easy", true));
    assert_eq!(text(&node, "Letter1/Date").text, "1 Feb 2027");
    assert!(on(&node, &format!("{CONTENT}/Letter0/{PIP}")) && !on(&node, &format!("{CONTENT}/Letter1/{PIP}")));
    assert!(node.find(&format!("{CONTENT}/Letter1/{}", inbox.rows[1].2)).is_some(), "the patch notes' own Open button");
    assert_eq!(inbox.clips["animators"][0]["path"], format!("{CONTENT}/Letter1/{PIP}"));
    // The bins: off at first, then on read letters only.
    let bins = |node: &Node| [0, 1].map(|i| on(node, &format!("{CONTENT}/Letter{i}/{BIN}")));
    assert_eq!(bins(&node), [false, false]);
    inbox.toggle_bins(&mut node);
    assert_eq!(bins(&node), [false, true]);
    assert!(on(&node, &format!("{BASE}/BinToggle/SelectedBackground")) && !on(&node, &format!("{BASE}/BinToggle/DisabledBackground")));
    // A press opens: read, and handed to the popup. The bin deletes.
    inbox.press(Some((0, false)));
    assert_eq!(inbox.opened.take().unwrap().id, "hello");
    inbox.press(Some((1, true)));
    assert!(inbox.opened.is_none());
    inbox.toggle_bins(&mut node);
    assert_eq!(bins(&node), [false, false]);
    inbox.show(&mut node, vec![], 0.0);
    assert!(on(&node, EMPTY));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_popup_has_the_link_only_with_an_address() {
    let dir = root("popup");
    let common = n("CommonPopup", json!([]), vec![n("AnimatedObject", json!([]), vec![n("Layout", json!([]), vec![n("Banner", json!([]), vec![txt("Title")]), txt("Body")])])]);
    std::fs::write(dir.join("ui/prefabs/CommonPopup.json"), common.to_string()).unwrap();
    let l = letters();
    let with = LetterPopup::open(&dir, &l[0], "Open").unwrap();
    let text = |p: &LetterPopup, path: &str| p.node.active_node(path).map(|n| n.txt.as_ref().unwrap().text.clone());
    assert_eq!(text(&with, &format!("{TEXT}/Address")).as_deref(), Some("https://example.com/a"), "where it goes is there to read");
    assert_eq!(text(&with, &format!("{PANEL}/LinkBtn/Text")).as_deref(), Some("Open"));
    let without = LetterPopup::open(&dir, &l[1], "Open").unwrap();
    assert!(text(&without, &format!("{TEXT}/Address")).is_none() && without.node.find(&format!("{PANEL}/LinkBtn")).is_none());
    assert_eq!(text(&without, &format!("{PANEL}/Title")).as_deref(), Some("RustTD6 1.0"));
    let _ = std::fs::remove_dir_all(&dir);
}
