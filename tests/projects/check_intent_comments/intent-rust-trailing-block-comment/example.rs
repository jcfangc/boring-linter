fn run() {
    prepare(); /* comment on prepare
    // Still inside the trailing comment. /* nested */
    */

    persist();
    cleanup(); /* comment on cleanup
    */

    // Retry only once to maintain the ordering guarantee.
    retry();
    next(); /* An empty line inside this comment is not a boundary.

    */
    finish();
}
