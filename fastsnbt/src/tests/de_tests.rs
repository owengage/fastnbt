use fastnbt::{ByteArray, IntArray, LongArray};
use serde::Deserialize;

use crate::from_str;

#[test]
fn test_num() {
    let input = "20b";
    let v: i32 = from_str(input).unwrap();
    assert_eq!(20, v);
    let input = "20s";
    let v: i32 = from_str(input).unwrap();
    assert_eq!(20, v);
    let input = "20l";
    let v: i32 = from_str(input).unwrap();
    assert_eq!(20, v);
    let input = "20l";
    let v: u8 = from_str(input).unwrap();
    assert_eq!(20, v);
}

#[test]
fn test_float() {
    let input = "50.";
    let f: f64 = from_str(input).unwrap();
    assert_eq!(50., f);
    let input = "-5000.e-2f";
    let f: f64 = from_str(input).unwrap();
    assert_eq!(-50., f);
    let input = "inf";
    let f: f64 = from_str(input).unwrap();
    assert_eq!(f64::INFINITY, f);
}

#[test]
fn test_str() {
    let input = "\"simple\"";
    let s: &str = from_str(input).unwrap();
    assert_eq!("simple", s);
    let input = "no+.quo0tes";
    let s: &str = from_str(input).unwrap();
    assert_eq!("no+.quo0tes", s);
    let input = "'this\\'is a string'";
    let s: String = from_str(input).unwrap();
    assert_eq!("this\'is a string", s);
    let input = "\"yet\\\"ano\\\\\\\"ther\"";
    let s: String = from_str(input).unwrap();
    assert_eq!("yet\"ano\\\"ther", s);
    assert!(from_str::<&str>("\"not closed").is_err());
    assert!(from_str::<&str>("test/").is_err());
}

#[test]
fn bare_strings_can_start_with_scalar_tokens() {
    #[derive(Deserialize)]
    struct Block<'a> {
        name: &'a str,
    }

    let block: Block = from_str("{name:infested_deepslate}").unwrap();
    assert_eq!(block.name, "infested_deepslate");
    for input in [
        "Infested",
        "nanotube",
        "true_north",
        "falsehood",
        "2b2t",
        "4s-rail",
        "3l.long",
        "2d_map",
        "1.5faster",
        "64x64",
        "-infested",
    ] {
        let value: &str = from_str(input).unwrap();
        assert_eq!(value, input);
        assert_eq!(value.as_ptr(), input.as_ptr());
    }
    let names: Vec<&str> = from_str("[infested_stone,1_21,true-blue]").unwrap();
    assert_eq!(names, ["infested_stone", "1_21", "true-blue"]);
}

#[test]
fn complete_scalars_still_have_precedence() {
    let values: (bool, bool, i8, i16, i32, i64, f32, f64) =
        from_str("[true,false,2b,4s,64,3L,1.5f,2.0d]").unwrap();
    assert_eq!(values, (true, false, 2, 4, 64, 3, 1.5, 2.0));
    let pair: (f32, f64) = from_str("[2f,-3D]").unwrap();
    assert_eq!(pair, (2.0, -3.0));
    assert_eq!(from_str::<f64>("infinity").unwrap(), f64::INFINITY);
    assert_eq!(from_str::<f32>("-InfinityF").unwrap(), f32::NEG_INFINITY);
    assert!(from_str::<f64>("NaN").unwrap().is_nan());
    assert!(from_str::<&str>("infested stone").is_err());
}

#[test]
fn test_seq() {
    let input = "[1b,2b,3b]";
    let bytes: Vec<u8> = from_str(input).unwrap();
    assert_eq!(&[1, 2, 3], bytes.as_slice());
    let input = "[1B,2,5.0e1D]";
    let data: (i8, u64, f64) = from_str(input).unwrap();
    assert_eq!((1, 2, 50.), data);
}

#[test]
fn test_map() {
    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct SimpleStruct<'a> {
        s: &'a str,
        x: i16,
    }

    let input = "{x:-10,s:test}";
    let data: SimpleStruct = from_str(input).unwrap();
    assert_eq!(SimpleStruct { s: "test", x: -10 }, data);
}

#[test]
fn test_bytearray() {
    let input = "[B;1b,-2b,3B]";
    let data: ByteArray = from_str(input).unwrap();
    assert_eq!(ByteArray::new(vec![1, -2, 3]), data);
}

#[test]
fn test_intarray() {
    let input = "[I;1,2,-3]";
    let data: IntArray = from_str(input).unwrap();
    assert_eq!(IntArray::new(vec![1, 2, -3]), data);
}

#[test]
fn test_longarray() {
    let input = "[L;1l,2L,-3l]";
    let data: LongArray = from_str(input).unwrap();
    assert_eq!(LongArray::new(vec![1, 2, -3]), data);
}

#[test]
fn test_unit() {
    #[derive(Deserialize)]
    struct UnitStruct;
    #[derive(Deserialize)]
    struct UnitField {
        _unit: (),
    }

    assert!(from_str::<UnitStruct>("{}").is_err());
    assert!(from_str::<UnitField>("{_unit: {}}").is_err());
}

#[test]
fn test_option() {
    #[derive(Deserialize)]
    struct StructWithOption {
        name: Option<String>
    }

    let some: StructWithOption = from_str(r#"{name:"Bob"}"#).unwrap();
    assert_eq!(some.name.unwrap(), "Bob");

    let none: StructWithOption = from_str("{}").unwrap();
    assert!(none.name.is_none());
}