//! The array types should survive formats that have no native byte type, and
//! so represent bytes as a sequence.

use std::fmt::Debug;

use serde::{de::DeserializeOwned, Serialize};

use crate::{ByteArray, IntArray, LongArray, Value};

fn check_round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(val: T) {
    let json = serde_json::to_string(&val).unwrap();
    assert_eq!(val, serde_json::from_str::<T>(&json).unwrap());
}

#[test]
fn byte_array_json_round_trip() {
    let arr = ByteArray::new(vec![0, 1, -1, i8::MIN, i8::MAX]);
    check_round_trip(arr.clone());
    check_round_trip(Value::ByteArray(arr));
    check_round_trip(ByteArray::new(vec![]));
}

#[test]
fn int_array_json_round_trip() {
    let arr = IntArray::new(vec![0, 1, -1, i32::MIN, i32::MAX]);
    check_round_trip(arr.clone());
    check_round_trip(Value::IntArray(arr));
    check_round_trip(IntArray::new(vec![]));
}

#[test]
fn long_array_json_round_trip() {
    let arr = LongArray::new(vec![0, 1, -1, i64::MIN, i64::MAX]);
    check_round_trip(arr.clone());
    check_round_trip(Value::LongArray(arr));
    check_round_trip(LongArray::new(vec![]));
}
