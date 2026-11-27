// The shared modern tests over the 26.3 tables.

macro_rules! golden {
    ($f:literal) => {
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/golden/26.3/", $f)
    };
}

macro_rules! reports {
    ($f:literal) => {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../.cache/mojang/26.3/generated/reports/",
            $f
        )
    };
}

include!("../modern_tests.rs");
