use network_parser_rs::*;
use core::convert::TryFrom;

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    ItemHeader {
        item_id: u16,
        flags: u8,
    }
}

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    PacketWithSizedVec {
        item_count: u8,
        items: Vec<ItemHeader>; item_count,
        footer: u16,
    }
}

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    PacketWithUnsizedVec {
        header: u8,
        items: Vec<ItemHeader>,
    }
}

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    PacketWithPrimitiveVec {
        count: u8,
        values: Vec<u16>; count,
    }
}

#[test]
fn test_sized_vec_of_network_parse_types() {
    let packet = PacketWithSizedVec {
        item_count: 2,
        items: vec![
            ItemHeader { item_id: 0x1234, flags: 0x01 },
            ItemHeader { item_id: 0x5678, flags: 0x02 },
        ],
        footer: 0xABCD,
    };

    let serialized: Vec<u8> = packet.clone().into();
    assert_eq!(serialized, vec![
        2,                      // item_count
        0x12, 0x34, 0x01,       // item 1
        0x56, 0x78, 0x02,       // item 2
        0xAB, 0xCD,             // footer
    ]);

    let parsed = PacketWithSizedVec::try_from(serialized).unwrap();
    assert_eq!(parsed, packet);
}

#[test]
fn test_unsized_vec_of_network_parse_types() {
    let packet = PacketWithUnsizedVec {
        header: 0xFF,
        items: vec![
            ItemHeader { item_id: 0x1111, flags: 0xAA },
            ItemHeader { item_id: 0x2222, flags: 0xBB },
            ItemHeader { item_id: 0x3333, flags: 0xCC },
        ],
    };

    let serialized: Vec<u8> = packet.clone().into();
    assert_eq!(serialized, vec![
        0xFF,                   // header
        0x11, 0x11, 0xAA,       // item 1
        0x22, 0x22, 0xBB,       // item 2
        0x33, 0x33, 0xCC,       // item 3
    ]);

    let parsed = PacketWithUnsizedVec::try_from(serialized).unwrap();
    assert_eq!(parsed, packet);
}

#[test]
fn test_sized_vec_of_primitives() {
    let packet = PacketWithPrimitiveVec {
        count: 3,
        values: vec![0x1000, 0x2000, 0x3000],
    };

    let serialized: Vec<u8> = packet.clone().into();
    assert_eq!(serialized, vec![
        3,                      // count
        0x10, 0x00,             // val 1
        0x20, 0x00,             // val 2
        0x30, 0x00,             // val 3
    ]);

    let parsed = PacketWithPrimitiveVec::try_from(serialized).unwrap();
    assert_eq!(parsed, packet);
}

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    MultiVecPacket {
        c1: u8,
        items1: Vec<ItemHeader>; c1,
        c2: u8,
        items2: Vec<u16>; c2,
    }
}

#[test]
fn test_multiple_sized_vecs() {
    let packet = MultiVecPacket {
        c1: 1,
        items1: vec![ItemHeader { item_id: 0xAAAA, flags: 0x11 }],
        c2: 2,
        items2: vec![0x0102, 0x0304],
    };

    let serialized: Vec<u8> = packet.clone().into();
    let parsed = MultiVecPacket::try_from(serialized.clone()).unwrap();
    assert_eq!(parsed, packet);
}
