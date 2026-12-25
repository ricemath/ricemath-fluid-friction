//! Observable boundaries for the float and batch mutation audit.

use ricemath_fluid_friction::Float;
use ricemath_fluid_friction::batch::BatchError;

#[test]
fn batch_error_preserves_both_lengths() {
    let error = BatchError::LengthMismatch {
        expected: 7,
        found: 3,
    };
    assert_eq!(error.to_string(), "length mismatch: expected 7, found 3");
}

#[test]
fn narrowing_preserves_nan_sign_and_leading_payload() {
    // IEEE binary64 payload bits 51..29 become binary32 bits 22..0;
    // signaling NaNs acquire the binary32 quiet bit.
    for (input, expected) in [
        (0x7ff0_0000_0000_0001, 0x7fc0_0000),
        (0xfff0_0000_2000_0000, 0xffc0_0001),
        (0x7ff8_0000_0000_0000, 0x7fc0_0000),
        (0xfffc_0000_e000_0000, 0xffe0_0007),
        (0x7fff_ffff_ffff_ffff, 0x7fff_ffff),
    ] {
        assert_eq!(
            <f32 as Float>::from_f64(f64::from_bits(input)).to_bits(),
            expected
        );
    }
}

#[test]
fn narrowing_at_smallest_normal_binary64_exponent_boundary() {
    // 2^-126 is exactly the smallest normal binary32 value. Adjacent
    // binary64 values and the halfway point below it round to that value.
    let normal = f64::from(f32::MIN_POSITIVE);
    let below = f64::from(f32::from_bits(0x007f_ffff));
    for value in [
        f64::from_bits(normal.to_bits() - 1),
        normal,
        below.midpoint(normal),
    ] {
        assert_eq!(<f32 as Float>::from_f64(value).to_bits(), 0x0080_0000);
        assert_eq!(<f32 as Float>::from_f64(-value).to_bits(), 0x8080_0000);
    }
}

#[test]
#[cfg(all(feature = "simd", feature = "std"))]
fn kernel_selection_in_fresh_processes() {
    use ricemath_fluid_friction::batch::batch_kernel;
    const CHILD: &str = "RICEMATH_MUTANTS_KERNEL_CHILD";
    if let Ok(expected) = std::env::var(CHILD) {
        assert_eq!(batch_kernel(), expected);
        return;
    }
    let supported = {
        #[cfg(target_arch = "x86_64")]
        {
            std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            cfg!(all(target_arch = "aarch64", target_feature = "neon"))
        }
    };
    if cfg!(target_arch = "aarch64") && !tool_present::tool_present("qemu-aarch64", "--version") {
        return;
    }
    for setting in [Some("scalar"), Some("auto"), None] {
        let vector = supported && setting != Some("scalar");
        let expected = if !vector {
            "scalar"
        } else if cfg!(target_arch = "aarch64") {
            "aarch64 neon"
        } else {
            "x86-64-v3 avx2"
        };
        let exe = std::env::current_exe().unwrap();
        let mut child = if cfg!(target_arch = "aarch64") {
            let mut command = std::process::Command::new("qemu-aarch64");
            command.args(["-L", "/usr/aarch64-linux-gnu"]).arg(&exe);
            command
        } else {
            std::process::Command::new(exe)
        };
        child.args(["--exact", "kernel_selection_in_fresh_processes"]);
        child.env(CHILD, expected);
        if let Some(setting) = setting {
            child.env("RICEMATH_FLUID_FRICTION_BATCH_KERNEL", setting);
        } else {
            child.env_remove("RICEMATH_FLUID_FRICTION_BATCH_KERNEL");
        }
        assert!(child.output().unwrap().status.success());
    }
}

#[cfg(all(feature = "simd", feature = "std"))]
#[path = "tool_present/mod.rs"]
mod tool_present;

#[test]
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
fn kernel_selection_with_masked_cpu_features() {
    // Exercise each side of AVX2 && FMA independently in fresh processes.
    // QEMU is optional outside the project gate environment.
    if !tool_present::tool_present("qemu-x86_64", "--version") {
        return;
    }
    for cpu in ["Haswell,-fma", "Haswell,-avx2", "Haswell,-avx2,-fma"] {
        let output = std::process::Command::new("qemu-x86_64")
            .args(["-cpu", cpu])
            .arg(std::env::current_exe().unwrap())
            .args(["--exact", "kernel_selection_in_fresh_processes"])
            .env("RICEMATH_MUTANTS_KERNEL_CHILD", "scalar")
            .env_remove("RICEMATH_FLUID_FRICTION_BATCH_KERNEL")
            .output()
            .unwrap();
        assert!(output.status.success(), "CPU {cpu}: {output:?}");
    }
}

#[test]
fn batch_chunk_results_and_length_errors_are_observable() {
    use ricemath_fluid_friction::Method;
    use ricemath_fluid_friction::batch::{
        darcy_weisbach_batch, friction_factor_batch, friction_factor_with_batch,
    };
    let re: Vec<f64> = (0..65)
        .map(|i| if i % 3 == 0 { 64.0 } else { 128.0 })
        .collect();
    let ed = [0.0; 65];
    let mut out = [Ok(-1.0); 65];
    for method in [None, Some(Method::Laminar), Some(Method::Blasius)] {
        if let Some(method) = method {
            friction_factor_with_batch(method, &re, &ed, &mut out).unwrap();
        } else {
            friction_factor_batch(&re, &ed, &mut out).unwrap();
        }
        for (i, value) in out.iter().enumerate() {
            assert_eq!(*value, Ok(if i % 3 == 0 { 1.0 } else { 0.5 }));
        }
    }
    let two = [2.0; 65];
    let fd: Vec<f64> = (0..65)
        .map(|i| if i % 3 == 0 { 2.0 } else { 4.0 })
        .collect();
    darcy_weisbach_batch(&fd, &two, &two, &two, &two, &mut out).unwrap();
    for (i, value) in out.iter().enumerate() {
        assert_eq!(*value, Ok(if i % 3 == 0 { 8.0 } else { 16.0 }));
    }
    let mismatch = Err(BatchError::LengthMismatch {
        expected: 65,
        found: 0,
    });
    assert_eq!(friction_factor_batch(&re, &[], &mut out), mismatch);
    assert_eq!(
        friction_factor_with_batch(Method::Laminar, &re, &[], &mut out),
        mismatch
    );
    assert_eq!(
        darcy_weisbach_batch(&fd, &[], &two, &two, &two, &mut out),
        mismatch
    );
}

#[test]
#[cfg(not(feature = "simd"))]
fn batch_kernel_without_simd_has_exact_scalar_label() {
    assert_eq!(ricemath_fluid_friction::batch::batch_kernel(), "scalar");
}
