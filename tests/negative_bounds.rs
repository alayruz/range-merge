#[path = "../src/rmerge.rs"]
mod rmerge;

use rmerge::parse_line;

#[test]
fn parses_negative_bounds_with_dots() {
    let range = parse_line("-5..-1").unwrap().unwrap();
    assert_eq!(range.start, -5);
    assert_eq!(range.end, -1);
}
