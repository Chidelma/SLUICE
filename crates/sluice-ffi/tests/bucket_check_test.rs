use sluice_ffi::BucketCheck;
use sluice_service::BucketState;

#[test]
fn a_ready_bucket_is_ready() {
    assert_eq!(BucketCheck::of(BucketState::Ready), BucketCheck::Ready);
}

#[test]
fn a_missing_bucket_will_be_created() {
    assert_eq!(
        BucketCheck::of(BucketState::Missing),
        BucketCheck::WillBeCreated
    );
}
