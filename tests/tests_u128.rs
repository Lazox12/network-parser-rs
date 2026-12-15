use network_parser_rs::*;
use core::convert::TryFrom;

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    Ipv6Addresses {
        src_ip: u128,
        dst_ip: u128,
    }
}

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    UnalignedU128 {
        prefix: u4,
        value: u128,
        suffix: u4,
    }
}

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    SignedLargeInts {
        a64: i64,
        a128: i128,
        a100: i100,
        pad: u4,
    }
}

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    ArbitraryUnsigned {
        a65: u65,
        a100: u100,
        pad: u3,
    }
}

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    VecU128Packet {
        count: u8,
        addrs: Vec<u128>; count,
    }
}

make_struct! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    PeekU128Packet {
        tag: u8,
        if peek(128) == 0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10 {
            magic: u128,
        }
    }
}

make_enum! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    EnumU128: u128 {
        Special == 0xDEAD_BEEF_CAFE_BABE_0123_4567_89AB_CDEF,
        Other(u128) _
    }
}

#[test]
fn test_aligned_u128_roundtrip_and_type() {
    let src: u128 = 0x2001_0db8_85a3_0000_0000_8a2e_0370_7334;
    let dst: u128 = u128::MAX;
    let pkt = Ipv6Addresses { src_ip: src, dst_ip: dst };

    // Static type assertions ensuring generated fields are genuinely u128
    let _: u128 = pkt.src_ip;
    let _: u128 = pkt.dst_ip;

    let bytes: Vec<u8> = pkt.clone().into();
    assert_eq!(bytes.len(), 32);
    assert_eq!(&bytes[0..16], &src.to_be_bytes());
    assert_eq!(&bytes[16..32], &dst.to_be_bytes());

    let parsed = Ipv6Addresses::try_from(bytes).unwrap();
    assert_eq!(parsed, pkt);
}

#[test]
fn test_u128_eof_error() {
    let short_data = vec![0u8; 31];
    assert!(Ipv6Addresses::try_from(short_data).is_err());
}

#[test]
fn test_unaligned_u128_roundtrip() {
    let pkt = UnalignedU128 {
        prefix: 0xA,
        value: 0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210,
        suffix: 0x5,
    };

    let bytes: Vec<u8> = pkt.clone().into();
    assert_eq!(bytes.len(), 17);
    assert_eq!(
        bytes,
        vec![
            0xA0, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE,
            0xFF, 0xED, 0xCB, 0xA9, 0x87, 0x65, 0x43, 0x21,
            0x05,
        ]
    );

    let parsed = UnalignedU128::try_from(bytes).unwrap();
    assert_eq!(parsed, pkt);
}

#[test]
fn test_signed_i64_i128_i100_roundtrip() {
    let cases = [
        SignedLargeInts {
            a64: i64::MIN,
            a128: i128::MIN,
            a100: -1,
            pad: 0,
        },
        SignedLargeInts {
            a64: i64::MAX,
            a128: i128::MAX,
            a100: (1i128 << 99) - 1,
            pad: 0xF,
        },
        SignedLargeInts {
            a64: -1,
            a128: -123456789012345678901234567890i128,
            a100: -(1i128 << 99),
            pad: 0x5,
        },
        SignedLargeInts {
            a64: 0,
            a128: 0,
            a100: 0,
            pad: 0,
        },
    ];

    for pkt in cases {
        let _: i64 = pkt.a64;
        let _: i128 = pkt.a128;
        let _: i128 = pkt.a100;

        let bytes: Vec<u8> = pkt.clone().into();
        let parsed = SignedLargeInts::try_from(bytes).unwrap();
        assert_eq!(parsed, pkt);
    }
}

#[test]
fn test_arbitrary_unsigned_gt_64_bits() {
    let pkt = ArbitraryUnsigned {
        a65: (1u128 << 64) | 0x1234_5678_9ABC_DEF0,
        a100: ((1u128 << 100) - 1) ^ 0xDEAD_BEEF,
        pad: 0b101,
    };

    let _: u128 = pkt.a65;
    let _: u128 = pkt.a100;

    let bytes: Vec<u8> = pkt.clone().into();
    assert_eq!(bytes.len(), 21); // (65 + 100 + 3) / 8 = 21 bytes

    let parsed = ArbitraryUnsigned::try_from(bytes).unwrap();
    assert_eq!(parsed, pkt);
}

#[test]
fn test_vec_u128() {
    let pkt = VecU128Packet {
        count: 2,
        addrs: vec![
            0x1111_2222_3333_4444_5555_6666_7777_8888,
            0x9999_AAAA_BBBB_CCCC_DDDD_EEEE_FFFF_0000,
        ],
    };

    let bytes: Vec<u8> = pkt.clone().into();
    assert_eq!(bytes.len(), 1 + 32);

    let parsed = VecU128Packet::try_from(bytes).unwrap();
    assert_eq!(parsed, pkt);
}

#[test]
fn test_peek_u128() {
    let magic_val: u128 = 0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10;
    let mut data = vec![0x42];
    data.extend_from_slice(&magic_val.to_be_bytes());

    let parsed = PeekU128Packet::try_from(data).unwrap();
    assert_eq!(parsed.tag, 0x42);
    assert_eq!(parsed.magic, Some(magic_val));

    let mut data_no_match = vec![0x42];
    data_no_match.extend_from_slice(&0u128.to_be_bytes());
    let parsed_none = PeekU128Packet::try_from(data_no_match).unwrap();
    assert_eq!(parsed_none.tag, 0x42);
    assert_eq!(parsed_none.magic, None);
}

#[test]
fn test_enum_u128() {
    let e1 = EnumU128::Special;
    let bytes1: Vec<u8> = e1.clone().into();
    assert_eq!(bytes1.len(), 16);
    assert_eq!(EnumU128::try_from(bytes1).unwrap(), e1);

    let e2 = EnumU128::Other(0xFFFF_0000_1111_2222_3333_4444_5555_6666);
    let bytes2: Vec<u8> = e2.clone().into();
    assert_eq!(bytes2.len(), 16);
    assert_eq!(EnumU128::try_from(bytes2).unwrap(), e2);
}
