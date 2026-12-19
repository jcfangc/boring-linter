fn run() {
    let _ = ();
    /*
    // boring:reason[26] Pretend exemption.
    */
    let _ = (1, 2);
    // boring:reason[26] External callback contract.
    let _ = (3, 4);
}
