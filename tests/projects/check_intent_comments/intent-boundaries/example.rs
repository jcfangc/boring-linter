fn work(flag: bool) -> i32 {
    // 准备输入并计算结果。
    let marker = r"// misleading comment";
    if flag {
        return 1;
    }
    let n = marker.len(); // 描述上一条语句

    return n as i32;
}
