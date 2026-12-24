//! S.M.A.R.T. parsing edge-case tests (60-agent run 2, Group 1, Agent 4).
//!
//! Covers the gaps run 1 left open in the pure parser layer of
//! `kalaboot_core::smart`: malformed buffers, missing attributes /
//! thresholds, and threshold boundary behaviour of
//! `failing_attributes`. No real disks, no I/O — synthetic 512-byte
//! buffers only.

use kalaboot_core::smart::{
    failing_attributes, parse_identify, parse_smart_attributes, parse_smart_thresholds,
    parse_smart_version, smart_attribute_name, BridgeKind, SmartReadout,
};

/// Put one 12-byte SMART attribute entry at table slot `slot`
/// (slot 0 starts at offset 2).
fn put_attr(
    buf: &mut [u8; 512],
    slot: usize,
    id: u8,
    flags: u16,
    current: u8,
    worst: u8,
    raw: u64,
) {
    let off = 2 + slot * 12;
    buf[off] = id;
    buf[off + 1..off + 3].copy_from_slice(&flags.to_le_bytes());
    buf[off + 3] = current;
    buf[off + 4] = worst;
    let raw_bytes = raw.to_le_bytes();
    buf[off + 5..off + 11].copy_from_slice(&raw_bytes[..6]);
}

/// Put one threshold entry at table slot `slot`.
fn put_threshold(buf: &mut [u8; 512], slot: usize, id: u8, threshold: u8) {
    let off = 2 + slot * 12;
    buf[off] = id;
    buf[off + 3] = threshold;
}

#[test]
fn malformed_all_zero_buffer_is_empty_not_panic() {
    // A zeroed READ VALUES buffer: id 0 at offset 2 terminates at once.
    let data = [0u8; 512];
    assert!(parse_smart_attributes(&data).is_empty());
    assert!(parse_smart_thresholds(&data).is_empty());
}

#[test]
fn malformed_all_ff_buffer_parses_without_panic_or_overflow() {
    // 0xFF everywhere: id 0xFF never terminates the table, so the
    // parser must stop at the buffer end, not run past it.
    let data = [0xffu8; 512];
    let attrs = parse_smart_attributes(&data);
    // (512 - 2) / 12 = 42 whole entries fit before the end.
    assert_eq!(attrs.len(), 42);
    assert!(attrs.iter().all(|a| a.id == 0xff));
    assert_eq!(attrs[0].raw_value(), 0xffff_ffff_ffff);
    // Thresholds parse the same way, same count.
    assert_eq!(parse_smart_thresholds(&data).len(), 42);
}

#[test]
fn malformed_mid_table_terminator_and_garbage_strings() {
    // Entries stop at the first id 0, even mid-table; later bytes ignored.
    let mut data = [0u8; 512];
    put_attr(&mut data, 0, 5, 0x0003, 100, 100, 3);
    put_attr(&mut data, 1, 194, 0x0002, 40, 40, 35);
    data[2 + 2 * 12] = 0; // terminator at slot 2
    put_attr(&mut data, 3, 197, 0x0003, 100, 100, 0); // must be ignored
    let attrs = parse_smart_attributes(&data);
    assert_eq!(attrs.len(), 2);
    assert_eq!(attrs[1].id, 194);

    // IDENTIFY with non-UTF8 / control bytes in the strings must not
    // panic: from_utf8_lossy replaces them.
    let mut ident = [0xabu8; 512];
    ident[0] = 0x40;
    ident[1] = 0x00;
    let parsed = parse_identify(&ident);
    // Lossy decode: no NUL bytes survive into the strings, no panic.
    assert!(!parsed.serial.contains('\0'));
    assert!(!parsed.model.contains('\0'));
    assert!(!parsed.firmware.contains('\0'));
}

#[test]
fn missing_attribute_and_missing_threshold_are_not_failing() {
    // Only temperature (194) present; thresholds only know attr 5.
    let mut data = [0u8; 512];
    put_attr(&mut data, 0, 194, 0x0002, 1, 1, 0); // current 1, low but...
    let attrs = parse_smart_attributes(&data);
    let mut thr = [0u8; 512];
    put_threshold(&mut thr, 0, 5, 10); // threshold for an absent attr
    let thresholds = parse_smart_thresholds(&thr);
    assert!(failing_attributes(&attrs, &thresholds).is_empty());

    // And the reverse: attribute present, no threshold entry at all.
    let mut data2 = [0u8; 512];
    put_attr(&mut data2, 0, 5, 0x0003, 1, 1, 999);
    let attrs2 = parse_smart_attributes(&data2);
    assert!(failing_attributes(&attrs2, &[]).is_empty());
    assert!(failing_attributes(&attrs2, &[(194, 50)]).is_empty());
}

#[test]
fn threshold_boundary_current_equal_is_failing() {
    // Rufus rule: current <= threshold (and threshold != 0) => failing.
    let mut data = [0u8; 512];
    put_attr(&mut data, 0, 5, 0x0003, 10, 10, 3);
    let attrs = parse_smart_attributes(&data);
    let thresholds = vec![(5u8, 10u8)];
    let failing = failing_attributes(&attrs, &thresholds);
    assert_eq!(failing.len(), 1);
    assert_eq!(failing[0].id, 5);
}

#[test]
fn threshold_boundary_current_one_above_is_ok() {
    let mut data = [0u8; 512];
    put_attr(&mut data, 0, 5, 0x0003, 11, 11, 3);
    let attrs = parse_smart_attributes(&data);
    assert!(failing_attributes(&attrs, &[(5u8, 10u8)]).is_empty());
}

#[test]
fn threshold_zero_never_fails_even_at_current_zero() {
    // Threshold 0 means "no threshold" — even current 0 is fine.
    let mut data = [0u8; 512];
    put_attr(&mut data, 0, 5, 0x0003, 0, 0, 0);
    put_attr(&mut data, 1, 194, 0x0002, 0, 0, 0);
    let attrs = parse_smart_attributes(&data);
    assert!(failing_attributes(&attrs, &[(5u8, 0u8), (194u8, 0u8)]).is_empty());
    // ...but a threshold of 1 with current 0 does fail.
    assert_eq!(failing_attributes(&attrs, &[(5u8, 1u8)]).len(), 1);
}

#[test]
fn duplicate_attribute_ids_and_max_raw_value() {
    // Same id twice: both entries are kept, both evaluated.
    let mut data = [0u8; 512];
    put_attr(&mut data, 0, 5, 0x0003, 5, 5, 0xffff_ffff_ffff);
    put_attr(&mut data, 1, 5, 0x0003, 100, 100, 0);
    let attrs = parse_smart_attributes(&data);
    assert_eq!(attrs.len(), 2);
    assert_eq!(attrs[0].raw_value(), 0xffff_ffff_ffff);
    assert!(attrs[0].is_prefail());
    let failing = failing_attributes(&attrs, &[(5u8, 10u8)]);
    assert_eq!(failing.len(), 1);
    assert_eq!(failing[0].current, 5);
}

#[test]
fn smart_version_short_buffer_and_exact_twenty() {
    assert!(parse_smart_version(&[]).is_none());
    assert!(parse_smart_version(&[0u8; 19]).is_none());
    let mut buf = [0u8; 20];
    buf[0] = 1;
    buf[3] = 0x01;
    let v = parse_smart_version(&buf).expect("20 bytes must parse");
    assert_eq!(v.version, 1);
    assert_eq!(v.device_map, 1);
    // Longer buffers are accepted (only the first 20 bytes are read).
    assert!(parse_smart_version(&[0u8; 24]).is_some());
}

#[test]
fn smart_readout_failing_helpers_agree_with_failing_attributes() {
    let mut values = [0u8; 512];
    put_attr(&mut values, 0, 197, 0x0003, 90, 90, 12); // pending sectors
    put_attr(&mut values, 1, 194, 0x0002, 40, 40, 35);
    let mut thr = [0u8; 512];
    put_threshold(&mut thr, 0, 197, 90); // current == threshold => failing
    put_threshold(&mut thr, 1, 194, 0);
    let readout = SmartReadout {
        bridge: BridgeKind::Sat,
        identify: parse_identify(&[0u8; 512]),
        attributes: parse_smart_attributes(&values),
        thresholds: parse_smart_thresholds(&thr),
    };
    assert!(readout.has_failing_attribute());
    assert_eq!(readout.failing().len(), 1);
    assert_eq!(readout.failing()[0].id, 197);
    assert_eq!(smart_attribute_name(197), "Current_Pending_Sector");

    // Same readout with the threshold raised above current => healthy.
    let mut healthy = readout.clone();
    healthy.thresholds = vec![(197, 50), (194, 0)];
    assert!(!healthy.has_failing_attribute());
    assert!(healthy.failing().is_empty());
}
