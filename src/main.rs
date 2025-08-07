fn main() {
  println!("This crate is for testing crate `def_oid` only. Test cases in this crate is not cover all possible case. Some test cases need to be done in the `def_oid` crate only.");
}

#[cfg(test)]
mod tests {
  use def_oid::{const_oid, oid};
  #[test]
  fn two_arcs_digit() {
    oid!("1.2");
  }
  #[test]
  fn two_large_arcs() {
    assert_eq!([206, 95], oid!("2.9999"));
  }
  #[test]
  fn five_arcs_with_large_final_arc() {
    assert_eq!([41, 3, 4, 171, 51], oid!("1.1.3.4.5555"));
  }
  #[test]
  fn const_cn_declare() {
    const_oid!(COMMON_NAME, "2.5.4.3");
    assert_eq!(COMMON_NAME, [85, 4, 3]);
  }
  #[test]
  fn const_oid_declare() {
    const_oid!(TEST, "1.2");
    assert_eq!(TEST, [42]);
  }
}
