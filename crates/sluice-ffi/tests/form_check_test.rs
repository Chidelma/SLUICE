use sluice_ffi::{FormCheck, PairForm};

fn filled() -> PairForm {
    PairForm {
        name: "Photos".to_string(),
        local_folder: "/home/me/Photos".to_string(),
        endpoint: " https://s3.example.com ".to_string(),
        region: "us-east-1".to_string(),
        bucket: "family".to_string(),
        prefix: String::new(),
        key_id: "key".to_string(),
        secret: "secret".to_string(),
    }
}

#[test]
fn a_filled_form_has_no_problem() {
    assert_eq!(FormCheck::problem(&filled()), None);
}

#[test]
fn a_blank_name_comes_first() {
    let form = PairForm {
        name: " ".to_string(),
        bucket: String::new(),
        ..filled()
    };
    assert_eq!(
        FormCheck::problem(&form).as_deref(),
        Some(FormCheck::MISSING_NAME)
    );
}

#[test]
fn a_missing_folder_is_named() {
    let form = PairForm {
        local_folder: String::new(),
        ..filled()
    };
    assert_eq!(
        FormCheck::problem(&form).as_deref(),
        Some(FormCheck::MISSING_FOLDER)
    );
}

#[test]
fn an_endpoint_without_a_scheme_is_refused() {
    let form = PairForm {
        endpoint: "s3.example.com".to_string(),
        ..filled()
    };
    assert_eq!(
        FormCheck::problem(&form).as_deref(),
        Some(FormCheck::BAD_ENDPOINT)
    );
}

#[test]
fn a_bare_scheme_is_refused() {
    let form = PairForm {
        endpoint: "https://".to_string(),
        ..filled()
    };
    assert_eq!(
        FormCheck::problem(&form).as_deref(),
        Some(FormCheck::BAD_ENDPOINT)
    );
}

#[test]
fn an_upper_case_scheme_is_accepted() {
    let form = PairForm {
        endpoint: "HTTP://minio.local:9000".to_string(),
        ..filled()
    };
    assert_eq!(FormCheck::problem(&form), None);
}

#[test]
fn a_missing_bucket_is_named() {
    let form = PairForm {
        bucket: String::new(),
        ..filled()
    };
    assert_eq!(
        FormCheck::problem(&form).as_deref(),
        Some(FormCheck::MISSING_BUCKET)
    );
}

#[test]
fn a_missing_secret_is_named() {
    let form = PairForm {
        secret: String::new(),
        ..filled()
    };
    assert_eq!(
        FormCheck::problem(&form).as_deref(),
        Some(FormCheck::MISSING_KEY)
    );
}
