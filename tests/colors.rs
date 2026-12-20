use masked::colors::{rgb, hex, hsl};

#[test]
fn hex_to_rgb() {
    assert_eq!(
        hex("#7CB342").unwrap(),
        rgb(124, 179, 66)
    );
}

#[test]
fn hex_boundaries() {
    assert_eq!(hex("#FFFFFF").unwrap(), rgb(255, 255, 255));
    assert_eq!(hex("#000000").unwrap(), rgb(0, 0, 0));
    assert_eq!(hex("#ff00ff").unwrap(), rgb(255, 0, 255));
}

#[test]
fn hex_invalid() {
    for value in ["7CB342", "#123", "#GGGGGG", "#é1234", ""] {
        assert!(hex(value).is_err());
    }
}

#[test]
fn hsl_to_rgb() {
    assert_eq!(
        hsl(0.0, 100.0, 50.0).unwrap(),
        rgb(255, 0, 0)
    );
}