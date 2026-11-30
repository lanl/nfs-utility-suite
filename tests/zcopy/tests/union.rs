use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

include!(concat!(env!("OUT_DIR"), "/unions.rs"));

use crate::unions::*;
use xdr_lib::Reader;

fn to_be_bytes_i32(val: i32) -> [u8; 4] {
    val.to_be_bytes()
}
fn to_be_bytes_u32(val: u32) -> [u8; 4] {
    val.to_be_bytes()
}
fn to_be_bytes_u64(val: u64) -> [u8; 8] {
    val.to_be_bytes()
}

#[test]
fn test_plant_kind_deserialize() {
    assert_eq!(
        PlantKind::deserialize(&to_be_bytes_i32(0)),
        Ok(PlantKind::Tree)
    );
    assert_eq!(
        PlantKind::deserialize(&to_be_bytes_i32(1)),
        Ok(PlantKind::Grass)
    );
    assert_eq!(
        PlantKind::deserialize(&to_be_bytes_i32(2)),
        Ok(PlantKind::Flower)
    );
    assert!(PlantKind::deserialize(&to_be_bytes_i32(3)).is_err());
}

#[test]
fn test_plant_reader() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(0));
    buf.extend_from_slice(&to_be_bytes_i32(15));
    let reader = PlantReader::new(&buf).unwrap();

    assert_eq!(reader.deserialize(), PlantRet::Tree(15));
    assert_eq!(reader.get_width().unwrap(), 8);
}

#[test]
fn test_plant_reader_empty() {
    assert!(PlantReader::new(&[]).is_err());
}

#[test]
fn test_plant_reader_invalid_enum() {
    let buf: &[u8] = &[0x0, 0x0, 0x0, 0x3];
    assert!(PlantReader::new(buf).is_err());
}

#[test]
fn test_plant_reader_no_data() {
    let buf: &[u8] = &[0x0, 0x0, 0x0, 0x2];
    assert!(PlantReader::new(buf).is_err());
}

#[test]
fn test_num_leaves_reader() {
    let buf = to_be_bytes_i32(0);
    let reader = NumLeavesReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), None);
    assert_eq!(reader.get_width().unwrap(), 4);

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_u32(100));
    let reader = NumLeavesReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), Some(100));
    assert_eq!(reader.get_width().unwrap(), 8);
}

#[test]
fn test_num_leaves_empty() {
    assert!(NumLeavesReader::new(&[]).is_err());
}

#[test]
fn test_num_leaves_no_data() {
    let buf: &[u8] = &[0x0, 0x0, 0x0, 0x1];
    assert!(NumLeavesReader::new(buf).is_err());
}

#[test]
fn test_maybe_a_plant_kind_reader() {
    let buf = to_be_bytes_i32(0);
    let reader = MaybeAPlantKindReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), None);
    assert_eq!(reader.get_width().unwrap(), 4);

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(1));
    let reader = MaybeAPlantKindReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), Some(PlantKind::Grass));
    assert_eq!(reader.get_width().unwrap(), 8);
}

#[test]
fn test_stuff_reader() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(-5));
    buf.extend_from_slice(&to_be_bytes_u64(999999999));

    let reader = StuffReader::new(&buf).unwrap();
    assert_eq!(reader.get_a(), -5);
    assert_eq!(reader.get_b(), 999999999);
    assert_eq!(reader.get_width().unwrap(), 12);
}

#[test]
fn test_maybe_stuff_reader() {
    let buf = to_be_bytes_i32(0);
    let reader = MaybeStuffReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), None);
    assert_eq!(reader.get_width().unwrap(), 4);

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(10));
    buf.extend_from_slice(&to_be_bytes_u64(20));

    let reader = MaybeStuffReader::new(&buf).unwrap();
    let result = reader.deserialize().unwrap();
    assert_eq!(result.get_a(), 10);
    assert_eq!(result.get_b(), 20);
    assert_eq!(reader.get_width().unwrap(), 16);
}

#[test]
fn test_has_string_reader() {
    let buf = to_be_bytes_i32(0);
    let reader = HasStringReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), None);
    assert_eq!(reader.get_width().unwrap(), 4);

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_u32(4));
    buf.extend_from_slice(b"Rust");

    let reader = HasStringReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), Some(OsStr::from_bytes(b"Rust")));
    assert_eq!(reader.get_width().unwrap(), 12);
}

#[test]
fn test_cases_deserialize() {
    assert_eq!(Cases::deserialize(&to_be_bytes_i32(1)), Ok(Cases::one));
    assert_eq!(Cases::deserialize(&to_be_bytes_i32(2)), Ok(Cases::two));
    assert_eq!(Cases::deserialize(&to_be_bytes_i32(3)), Ok(Cases::three));
}

#[test]
fn test_stuff_or_plant_reader() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(50));
    buf.extend_from_slice(&to_be_bytes_u64(100));
    let reader = StuffOrPlantReader::new(&buf).unwrap();
    assert!(matches!(reader.deserialize(), StuffOrPlantRet::one(_)));
    assert_eq!(reader.get_width().unwrap(), 16);

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(2));
    buf.extend_from_slice(&to_be_bytes_i32(2));
    let reader = StuffOrPlantReader::new(&buf).unwrap();
    assert_eq!(
        reader.deserialize(),
        StuffOrPlantRet::two(PlantKind::Flower)
    );
    assert_eq!(reader.get_width().unwrap(), 8);

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(3));
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(500));
    let reader = StuffOrPlantReader::new(&buf).unwrap();
    assert!(matches!(reader.deserialize(), StuffOrPlantRet::three(_)));
    assert_eq!(reader.get_width().unwrap(), 12);
}

#[test]
fn test_same_width_different_stuff_reader() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(10));
    buf.extend_from_slice(&to_be_bytes_i32(20));
    buf.extend_from_slice(&to_be_bytes_i32(30));

    let reader = SameWidthDifferentStuffReader::new(&buf).unwrap();
    assert_eq!(reader.get_width().unwrap(), 12);
}

#[test]
fn test_stuff_or_plant2_reader() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(2));
    buf.extend_from_slice(&to_be_bytes_i32(100));
    buf.extend_from_slice(&to_be_bytes_i32(200));
    buf.extend_from_slice(&to_be_bytes_i32(300));
    let reader = StuffOrPlant2Reader::new(&buf).unwrap();
    assert!(matches!(reader.deserialize(), StuffOrPlant2Ret::two(_)));
    assert_eq!(reader.get_width().unwrap(), 16);

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(99));
    buf.extend_from_slice(&to_be_bytes_i32(3));
    let reader = StuffOrPlant2Reader::new(&buf).unwrap();
    assert_eq!(
        reader.deserialize(),
        StuffOrPlant2Ret::Default(Cases::three)
    );
    assert_eq!(reader.get_width().unwrap(), 8);
}

#[test]
fn test_stuff_or_plant2_default_nodata() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(99));
    assert!(StuffOrPlant2Reader::new(&buf).is_err());
}

#[test]
fn test_bar_reader() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(42));

    let reader = BarReader::new(&buf).unwrap();
    assert!(matches!(reader.deserialize(), BarRet::one(42)));
    assert_eq!(reader.get_width().unwrap(), 8);

    // Case two: enum discriminant 2 (Cases::two) + void (0 additional bytes)
    let buf = to_be_bytes_i32(2);
    let reader = BarReader::new(&buf).unwrap();
    assert!(matches!(reader.deserialize(), BarRet::two));
    assert_eq!(reader.get_width().unwrap(), 4);
}

#[test]
fn test_an_option_reader() {
    let buf = to_be_bytes_i32(0);
    let reader = AnOptionReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), None);
    assert_eq!(reader.get_width().unwrap(), 4);

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(100));

    let reader = AnOptionReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), Some(100));
    assert_eq!(reader.get_width().unwrap(), 8);
}

#[test]
fn test_foo_reader() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(99));

    let reader = FooReader::new(&buf).unwrap();
    assert_eq!(reader.get_width().unwrap(), 12);

    let buf = to_be_bytes_i32(2);
    let reader = FooReader::new(&buf).unwrap();
    assert_eq!(reader.get_width().unwrap(), 4);
}

#[test]
fn test_has_string_reader_width_follows_string_length() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_u32(11));
    buf.extend_from_slice(b"hello world\0");

    let reader = HasStringReader::new(&buf).unwrap();
    assert_eq!(
        reader.deserialize(),
        Some(OsStr::from_bytes(b"hello world"))
    );
    assert_eq!(reader.get_width().unwrap(), 4 + 4 + 12);

    // The padding is part of the width, so a buffer without it is too short:
    assert!(HasStringReader::new(&buf[..buf.len() - 1]).is_err());
}

#[test]
fn test_foo_reader_absent_optional() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(0));

    let reader = FooReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), FooRet::one(None));
    assert_eq!(reader.get_width().unwrap(), 8);
}

#[test]
fn test_no_default_reader_union_arm() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(2));
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(7));

    let reader = NoDefaultReader::new(&buf).unwrap();
    assert_eq!(reader.get_width().unwrap(), 12);

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(2));
    buf.extend_from_slice(&to_be_bytes_i32(0));

    let reader = NoDefaultReader::new(&buf).unwrap();
    assert_eq!(reader.get_width().unwrap(), 8);
}

#[test]
fn test_non_void_bool_reader() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(42));

    let reader = NonVoidBoolReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), NonVoidBoolRet::one(42));
    assert_eq!(reader.get_width().unwrap(), 8);

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(2));
    buf.extend_from_slice(&to_be_bytes_u32(5));
    buf.extend_from_slice(&[1, 2, 3, 4, 5, 0, 0, 0]);

    let reader = NonVoidBoolReader::new(&buf).unwrap();
    assert_eq!(
        reader.deserialize(),
        NonVoidBoolRet::two([1u8, 2, 3, 4, 5].as_slice())
    );
    assert_eq!(reader.get_width().unwrap(), 4 + 4 + 8);
    assert!(NonVoidBoolReader::new(&buf[..buf.len() - 1]).is_err());

    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1234));
    buf.extend_from_slice(&to_be_bytes_i32(9));

    let reader = NonVoidBoolReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), NonVoidBoolRet::Default(9));
    assert_eq!(reader.get_width().unwrap(), 8);
}

#[test]
fn test_varlen_default_reader() {
    // A union arm which is itself a variable-width union:
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_u32(6));
    buf.extend_from_slice(b"ferris\0\0");

    let reader = VarlenDefaultReader::new(&buf).unwrap();
    assert_eq!(reader.get_width().unwrap(), 4 + 4 + 4 + 8);
    assert!(VarlenDefaultReader::new(&buf[..buf.len() - 1]).is_err());

    // A variable-width default arm:
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1234));
    buf.extend_from_slice(&to_be_bytes_u32(9));
    buf.extend_from_slice(b"rustacean\0\0\0");

    let reader = VarlenDefaultReader::new(&buf).unwrap();
    assert_eq!(
        reader.deserialize(),
        VarlenDefaultRet::Default(OsStr::from_bytes(b"rustacean"))
    );
    assert_eq!(reader.get_width().unwrap(), 4 + 4 + 12);
    assert!(VarlenDefaultReader::new(&buf[..buf.len() - 1]).is_err());
}

#[test]
fn test_borrowing_default_reader() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(2));
    buf.extend_from_slice(&to_be_bytes_i32(5));

    let reader = BorrowingDefaultReader::new(&buf).unwrap();
    assert_eq!(reader.deserialize(), BorrowingDefaultRet::two(5));
    assert_eq!(reader.get_width().unwrap(), 8);

    // Only the default arm borrows from the buffer:
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1234));
    buf.extend_from_slice(&to_be_bytes_u32(6));
    buf.extend_from_slice(b"ferris\0\0");

    let reader = BorrowingDefaultReader::new(&buf).unwrap();
    assert_eq!(
        reader.deserialize(),
        BorrowingDefaultRet::Default(OsStr::from_bytes(b"ferris"))
    );
    assert_eq!(reader.get_width().unwrap(), 4 + 4 + 8);
}

#[test]
fn test_has_iterators_fixed_width_array() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_u32(2));
    for (a, b) in [(1, 2), (3, 4)] {
        buf.extend_from_slice(&to_be_bytes_i32(a));
        buf.extend_from_slice(&to_be_bytes_u64(b));
    }

    let reader = HasIteratorsReader::new(&buf).unwrap();
    assert_eq!(reader.get_width().unwrap(), 4 + 4 + 2 * 12);

    let HasIteratorsRet::one(stuff) = reader.deserialize() else {
        panic!("wrong arm");
    };
    let stuff: Vec<(i32, u64)> = stuff
        .map(|s| s.map(|s| (s.get_a(), s.get_b())).unwrap())
        .collect();
    assert_eq!(stuff, vec![(1, 2), (3, 4)]);

    assert!(HasIteratorsReader::new(&buf[..buf.len() - 1]).is_err());
}

#[test]
fn test_has_iterators_variable_width_array() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(2));
    buf.extend_from_slice(&to_be_bytes_u32(2));
    buf.extend_from_slice(&to_be_bytes_i32(1));
    buf.extend_from_slice(&to_be_bytes_u32(5));
    buf.extend_from_slice(b"hello\0\0\0");
    buf.extend_from_slice(&to_be_bytes_i32(0));

    let reader = HasIteratorsReader::new(&buf).unwrap();
    assert_eq!(reader.get_width().unwrap(), 4 + 4 + 16 + 4);

    let HasIteratorsRet::two(strings) = reader.deserialize() else {
        panic!("wrong arm");
    };
    let strings: Vec<HasStringReader> = strings.map(|s| s.unwrap()).collect();
    let strings: Vec<Option<&OsStr>> = strings.iter().map(|s| s.deserialize()).collect();
    assert_eq!(strings, vec![Some(OsStr::from_bytes(b"hello")), None]);

    // Asking for the width does not depend on how far a returned iterator was advanced:
    assert_eq!(reader.get_width().unwrap(), 4 + 4 + 16 + 4);

    assert!(HasIteratorsReader::new(&buf[..buf.len() - 1]).is_err());
}

#[test]
fn test_has_iterators_linked_list() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&to_be_bytes_i32(3));
    for data in [10, 20] {
        buf.extend_from_slice(&to_be_bytes_i32(1));
        buf.extend_from_slice(&to_be_bytes_i32(data));
    }
    buf.extend_from_slice(&to_be_bytes_i32(0));

    let reader = HasIteratorsReader::new(&buf).unwrap();
    assert_eq!(reader.get_width().unwrap(), 4 + 2 * 8 + 4);

    let HasIteratorsRet::three(list) = reader.deserialize() else {
        panic!("wrong arm");
    };
    let list: Vec<i32> = list.map(|node| node.unwrap().get_data()).collect();
    assert_eq!(list, vec![10, 20]);

    // An empty list is just the terminating discriminant:
    let mut empty = Vec::new();
    empty.extend_from_slice(&to_be_bytes_i32(3));
    empty.extend_from_slice(&to_be_bytes_i32(0));
    assert_eq!(
        HasIteratorsReader::new(&empty)
            .unwrap()
            .get_width()
            .unwrap(),
        8
    );

    // A list without its terminating discriminant is rejected:
    assert!(HasIteratorsReader::new(&buf[..buf.len() - 4]).is_err());
}
