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

#[test]
fn leet_search_insert() {
    assert_eq!(search_insert(vec![1, 3, 5, 6], 5), 2);
    assert_eq!(search_insert(vec![1, 3, 5, 6], 2), 1);
    assert_eq!(search_insert(vec![1, 3, 5, 6], 7), 4);
}
