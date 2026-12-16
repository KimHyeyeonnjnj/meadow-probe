use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("meadow_probe")
        .unwrap()
        .assert()
        .success();
}