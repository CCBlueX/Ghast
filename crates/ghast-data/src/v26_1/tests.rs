// The shared modern tests over the 26.1 tables.

macro_rules! golden {
    ($f:literal) => {
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/golden/26.1/", $f)
    };
}

macro_rules! reports {
    ($f:literal) => {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../.cache/mojang/26.1.2/reports/reports/",
            $f
        )
    };
}

include!("../modern_tests.rs");
