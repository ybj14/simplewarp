use super::should_offer_diagnosis;

#[test]
fn quiet_negative_results_but_keep_real_errors() {
    assert!(!should_offer_diagnosis("/usr/bin/grep absent file", 1));
    assert!(!should_offer_diagnosis("diff a b", 1));
    assert!(should_offer_diagnosis("grep [ file", 2));
    assert!(should_offer_diagnosis("npm install", 1));
    assert!(should_offer_diagnosis("unknown_command", 127));
}
