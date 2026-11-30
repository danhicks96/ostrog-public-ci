//! OST-117: the comments that give the grudge that sends a host say the number the rule uses.

#[test]
fn the_grudge_docs_name_the_host_rule() {
    assert_eq!(hf_sim::threat::GRUDGE_HOST, 4);
    for (name, src) in [
        ("expedition.rs", include_str!("../src/expedition.rs")),
        ("siege.rs", include_str!("../src/siege.rs")),
    ] {
        assert!(
            src.contains("at four")
                && !src.contains("at two they send")
                && !src.contains("at two it sends"),
            "{name} gives the host grudge as something other than four"
        );
    }
}
