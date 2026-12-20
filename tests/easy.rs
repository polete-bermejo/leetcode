use leetcode::easy::*;

/// ========================================
///         EASY LEETCODE PROBLEMS
/// ========================================

#[test]
fn leet_is_palindrome() {
    assert!(is_palindrome(14541), "Should be true");
    assert!(is_palindrome(1454114541), "Should be true");
    assert!(!is_palindrome(1234554621), "Should be false");
    assert!(!is_palindrome(75029384), "Should be false");
}
