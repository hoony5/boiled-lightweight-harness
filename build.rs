use std::fs;

fn main() {
    println!("cargo:rerun-if-changed=Cargo.lock");
    let lock = fs::read_to_string("Cargo.lock").expect("read the locked Agent Flow dependencies");
    let mut sources = lock.lines().filter_map(|line| {
        line.strip_prefix("source = \"git+https://github.com/hoony5/boiled-agent-flow.git")
    });
    let first = sources.next().expect("locked Agent Flow source");
    assert!(
        sources.all(|source| source == first),
        "Agent Flow pins differ"
    );
    let (requested, resolved) = first
        .strip_prefix("?rev=")
        .and_then(|source| source.strip_suffix('"'))
        .and_then(|source| source.split_once('#'))
        .expect("locked Agent Flow revision");
    assert!(
        requested == resolved
            && resolved.len() == 40
            && resolved.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "Agent Flow must resolve to its full Git pin"
    );
    println!("cargo:rustc-env=BOILED_AGENT_FLOW_REVISION={resolved}");
}
