use sluice_gtk::{ExternalDrive, MountFacts};

fn mount(name: &str, path: Option<&str>, can_unmount: bool) -> MountFacts {
    MountFacts {
        name: name.to_string(),
        path: path.map(str::to_string),
        can_unmount,
    }
}

#[test]
fn only_local_mounts_the_user_can_unmount_are_drives() {
    let drives = MountFacts::drives(&[
        mount("Filesystem root", Some("/"), false),
        mount("Phone", None, true),
        mount("Backup", Some("/media/me/Backup"), true),
    ]);
    assert_eq!(
        drives,
        vec![ExternalDrive {
            name: "Backup".to_string(),
            path: "/media/me/Backup".to_string(),
        }]
    );
}
