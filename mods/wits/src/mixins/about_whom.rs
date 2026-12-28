fn about_whom(root: &Context) {
    let last = root.last_child();
    let ours = matches!(last.literals.first().map(String::as_str), Some("wits" | "witsop"));
    ::mod_wits::kept::set_sent_along(ours && last.command == Some("native_mod_command"));
}
