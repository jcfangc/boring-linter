use super::*;
#[test]
fn deletion_and_first_line() {
    assert_eq!(range("@@ -3 +2,0 @@").unwrap(), 2..=3);
    assert_eq!(range("@@ -0,0 +1 @@").unwrap(), 1..=2);
    assert!(range("@@ -1 +oops @@").is_err());
}
proptest::proptest! {
 #[test]
 fn context_covers_exactly_the_post_image(start in 2usize..10000,len in 0usize..1000){
 let span=range(&format!("@@ -1 +{start},{len} @@")).unwrap();
 assert_eq!(span.start(),&(if len==0{start}else{start-1}));
 assert_eq!(*span.end(),start+len.max(1));
 }
}
