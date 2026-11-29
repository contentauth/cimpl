// Keep this the only test in this file. The allocator could give the freed
// address to another test's tracked buffer.

#[test]
fn test_allocation_tracking_double_free_string() {
    let c_string = cimpl::to_c_string("test allocation tracking".to_string());
    assert!(!c_string.is_null());

    assert_eq!(cimpl::cimpl_free(c_string.cast()), 0);
    assert_eq!(cimpl::cimpl_free(c_string.cast()), -1);

    let error = cimpl::Error::take_last().expect("cimpl_free sets the last error");
    assert_eq!(error.variant(), Some("UntrackedPointer"));
}
