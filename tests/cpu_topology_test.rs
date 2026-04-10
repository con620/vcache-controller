use vcache_controller::cpu_topology::compute_vcache_mask;

#[test]
fn test_single_ccd_8_core_x3d() {
    // 7800X3D / 9800X3D: 8 physical cores, 16 logical (HT), all V-Cache
    let mask = compute_vcache_mask(true, 16);
    assert_eq!(mask, 0xFFFF);
}

#[test]
fn test_dual_ccd_16_core_x3d() {
    // 7950X3D / 9950X3D: 16 physical, 32 logical, V-Cache on CCD0 only
    let mask = compute_vcache_mask(true, 32);
    assert_eq!(mask, 0xFFFF); // first 16 logical cores (CCD0)
}

#[test]
fn test_dual_ccd_12_core_x3d() {
    // 9900X3D: 12 physical, 24 logical, V-Cache on CCD0
    let mask = compute_vcache_mask(true, 24);
    assert_eq!(mask, 0xFFF); // first 12 logical cores (CCD0)
}

#[test]
fn test_non_x3d_returns_zero() {
    let mask = compute_vcache_mask(false, 16);
    assert_eq!(mask, 0);
}

#[test]
fn test_single_ccd_6_core_x3d() {
    // Hypothetical 6-core X3D: 6 physical, 12 logical, all V-Cache
    let mask = compute_vcache_mask(true, 12);
    assert_eq!(mask, 0xFFF);
}
