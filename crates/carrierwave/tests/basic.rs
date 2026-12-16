use carrierwave::{MemoryStorage, Storage, Transform, UploadedFile, Uploader, UploaderError};

#[test]
fn sanitizes_filenames_and_rejects_traversal() {
    assert_eq!(
        Uploader::sanitize_filename("My Photo.PNG").unwrap(),
        "My_Photo.PNG"
    );
    assert_eq!(
        Uploader::sanitize_filename("report-2026_final.pdf").unwrap(),
        "report-2026_final.pdf"
    );
    assert_eq!(
        Uploader::sanitize_filename("r\u{e9}sum\u{e9}.pdf").unwrap(),
        "r_sum_.pdf"
    );
    assert_eq!(
        Uploader::sanitize_filename(""),
        Err(UploaderError::EmptyFilename)
    );
    assert_eq!(
        Uploader::sanitize_filename("../secret"),
        Err(UploaderError::InvalidFilename)
    );
    assert_eq!(
        Uploader::sanitize_filename("a/b.txt"),
        Err(UploaderError::InvalidFilename)
    );
    assert_eq!(
        Uploader::sanitize_filename("a\\b.txt"),
        Err(UploaderError::InvalidFilename)
    );
    assert_eq!(
        Uploader::sanitize_filename("."),
        Err(UploaderError::InvalidFilename)
    );
}

#[test]
fn stores_retrieves_and_removes_files() {
    let uploader = Uploader::new("avatars");
    let mut storage = MemoryStorage::default();
    let file = UploadedFile::new("My Photo.PNG", vec![1, 2, 3]).with_content_type("image/png");
    let stored = uploader.store(&mut storage, &file).unwrap();
    assert_eq!(stored.filename, "My_Photo.PNG");
    assert_eq!(stored.path, "avatars/My_Photo.PNG");
    assert_eq!(stored.url, "/uploads/avatars/My_Photo.PNG");
    assert_eq!(stored.transform, None);
    assert_eq!(
        storage.retrieve("avatars/My_Photo.PNG"),
        Some(&[1, 2, 3][..])
    );
    assert_eq!(
        uploader.retrieve(&storage, "My Photo.PNG").unwrap(),
        Some(&[1, 2, 3][..])
    );
    assert_eq!(uploader.url(&storage, "My Photo.PNG").unwrap(), stored.url);
    assert!(uploader.remove(&mut storage, "My Photo.PNG").unwrap());
    assert!(!uploader.remove(&mut storage, "My Photo.PNG").unwrap());
    assert_eq!(storage.retrieve("avatars/My_Photo.PNG"), None);
}

#[test]
fn rejects_empty_files_and_bad_versions() {
    let uploader = Uploader::new("files");
    let mut storage = MemoryStorage::default();
    let empty = UploadedFile::new("a.txt", Vec::new());
    assert_eq!(
        uploader.store(&mut storage, &empty),
        Err(UploaderError::EmptyFile)
    );
    let file = UploadedFile::new("photo.png", vec![9]);
    assert_eq!(
        uploader.store_version(&mut storage, &file, "../x", Transform::Rotate(90)),
        Err(UploaderError::InvalidFilename)
    );
}

#[test]
fn stores_named_versions_with_transform() {
    let uploader = Uploader::new("images");
    let mut storage = MemoryStorage::default();
    let file = UploadedFile::new("photo.png", vec![7, 8]);
    let thumb = uploader
        .store_version(&mut storage, &file, "thumb", Transform::Resize(100, 100))
        .unwrap();
    assert_eq!(thumb.filename, "photo_thumb.png");
    assert_eq!(thumb.path, "images/photo_thumb.png");
    assert_eq!(thumb.url, "/uploads/images/photo_thumb.png");
    assert_eq!(thumb.transform, Some(Transform::Resize(100, 100)));
    assert_eq!(
        storage.retrieve("images/photo_thumb.png"),
        Some(&[7, 8][..])
    );
    let no_ext = UploadedFile::new("avatar", vec![1]);
    let small = uploader
        .store_version(&mut storage, &no_ext, "small", Transform::Crop(10, 10))
        .unwrap();
    assert_eq!(small.filename, "avatar_small");
}

#[test]
fn path_trims_store_directory_slashes_and_handles_empty_directories() {
    for dir in ["", "/", "///"] {
        assert_eq!(Uploader::new(dir).path("a.png"), "a.png");
    }
    assert_eq!(Uploader::new("/avatars/").path("a.png"), "avatars/a.png");
    assert_eq!(Uploader::new("avatars//").path("a.png"), "avatars/a.png");
    assert_eq!(Uploader::new("a/b").path("x"), "a/b/x");
    let mut storage = MemoryStorage::default();
    let uploader = Uploader::new("/");
    let stored = uploader
        .store(&mut storage, &UploadedFile::new("a.txt", vec![1]))
        .unwrap();
    assert_eq!(stored.path, "a.txt");
    assert_eq!(stored.url, "/uploads/a.txt");
}

#[test]
fn sanitize_keeps_hidden_files_and_replaces_other_symbols() {
    assert_eq!(
        Uploader::sanitize_filename(".gitignore").unwrap(),
        ".gitignore"
    );
    assert_eq!(
        Uploader::sanitize_filename("a b@c#.png").unwrap(),
        "a_b_c_.png"
    );
    assert_eq!(Uploader::sanitize_filename("a\tb.png").unwrap(), "a_b.png");
    assert_eq!(
        Uploader::sanitize_filename("photo..png"),
        Err(UploaderError::InvalidFilename)
    );
    assert_eq!(
        Uploader::sanitize_filename("..."),
        Err(UploaderError::InvalidFilename)
    );
    assert_eq!(
        Uploader::sanitize_filename(".."),
        Err(UploaderError::InvalidFilename)
    );
}

#[test]
fn version_names_handle_dots_and_extensions() {
    let uploader = Uploader::new("files");
    let mut storage = MemoryStorage::default();
    let names = [
        ("archive.tar.gz", "archive.tar_thumb.gz"),
        (".profile", ".profile_thumb"),
        ("photo.", "photo_thumb."),
        ("README", "README_thumb"),
    ];
    for (original, expected) in names {
        let file = UploadedFile::new(original, vec![1]);
        let stored = uploader
            .store_version(&mut storage, &file, "thumb", Transform::Rotate(90))
            .unwrap();
        assert_eq!(stored.filename, expected);
        assert_eq!(stored.transform, Some(Transform::Rotate(90)));
        assert_eq!(
            storage.retrieve(&format!("files/{expected}")),
            Some(&[1u8][..])
        );
    }
    let small = uploader
        .store_version(
            &mut storage,
            &UploadedFile::new("README", vec![2]),
            "small",
            Transform::Crop(1, 2),
        )
        .unwrap();
    assert_eq!(small.filename, "README_small");
}

#[test]
fn rejects_blank_control_and_traversal_versions_and_empty_files() {
    let uploader = Uploader::new("files");
    let mut storage = MemoryStorage::default();
    let file = UploadedFile::new("photo.png", vec![9]);
    for version in ["", "   ", ".", "../x", "a/b", "a\\b", "a..b", "a\nb"] {
        assert_eq!(
            uploader.store_version(&mut storage, &file, version, Transform::Rotate(90)),
            Err(UploaderError::InvalidFilename),
            "version {version:?} should be rejected"
        );
    }
    let empty = UploadedFile::new("photo.png", Vec::new());
    assert_eq!(
        uploader.store_version(&mut storage, &empty, "thumb", Transform::Rotate(90)),
        Err(UploaderError::EmptyFile)
    );
    assert_eq!(storage.retrieve("files/photo_thumb.png"), None);
}

#[test]
fn all_transform_variants_are_recorded_and_versions_coexist() {
    let uploader = Uploader::new("images");
    let mut storage = MemoryStorage::default();
    let file = UploadedFile::new("photo.png", vec![7, 8]);
    let versions = [
        ("resize", Transform::Resize(320, 200)),
        ("crop", Transform::Crop(100, 100)),
        ("rotate", Transform::Rotate(270)),
    ];
    for (version, transform) in versions {
        let stored = uploader
            .store_version(&mut storage, &file, version, transform)
            .unwrap();
        assert_eq!(stored.transform, Some(transform));
        assert_eq!(
            storage.retrieve(&format!("images/photo_{version}.png")),
            Some(&[7, 8][..])
        );
    }
    assert_eq!(uploader.retrieve(&storage, "photo.png").unwrap(), None);
}

#[test]
fn storing_same_filename_overwrites_and_delete_tracks_existence() {
    let mut storage = MemoryStorage::default();
    let uploader = Uploader::new("cache");
    uploader
        .store(&mut storage, &UploadedFile::new("a.bin", vec![1]))
        .unwrap();
    let second = uploader
        .store(&mut storage, &UploadedFile::new("a.bin", vec![2, 3]))
        .unwrap();
    assert_eq!(second.path, "cache/a.bin");
    assert_eq!(storage.retrieve("cache/a.bin"), Some(&[2, 3][..]));
    assert!(storage.delete("cache/a.bin"));
    assert!(!storage.delete("cache/a.bin"));
    assert_eq!(storage.retrieve("cache/a.bin"), None);
}

#[test]
fn retrieve_remove_and_url_validate_original_names() {
    let mut storage = MemoryStorage::default();
    let uploader = Uploader::new("files");
    assert_eq!(
        uploader.retrieve(&storage, "../secret"),
        Err(UploaderError::InvalidFilename)
    );
    assert_eq!(
        uploader.remove(&mut storage, "a/b"),
        Err(UploaderError::InvalidFilename)
    );
    assert_eq!(
        uploader.url(&storage, ""),
        Err(UploaderError::EmptyFilename)
    );
    uploader
        .store(&mut storage, &UploadedFile::new("My File.txt", vec![4]))
        .unwrap();
    assert_eq!(
        uploader.retrieve(&storage, "My File.txt").unwrap(),
        Some(&[4][..])
    );
    assert_eq!(
        uploader.retrieve(&storage, "My_File.txt").unwrap(),
        Some(&[4][..])
    );
    assert_eq!(
        uploader.url(&storage, "My File.txt").unwrap(),
        "/uploads/files/My_File.txt"
    );
}

#[test]
fn uploaded_file_builder_and_content_type_are_preserved() {
    let plain = UploadedFile::new("a.txt", b"hello".to_vec());
    assert_eq!(plain.content_type, None);
    let typed = plain.clone().with_content_type("text/plain");
    assert_eq!(typed.content_type.as_deref(), Some("text/plain"));
    assert_eq!(typed.filename, "a.txt");
    assert_eq!(typed.data, b"hello");
    let mut storage = MemoryStorage::default();
    let stored = Uploader::new("docs").store(&mut storage, &typed).unwrap();
    assert_eq!(stored.filename, "a.txt");
    assert_eq!(storage.retrieve("docs/a.txt"), Some(b"hello".as_slice()));
}

#[test]
fn arbitrary_bytes_round_trip_unchanged() {
    let data = vec![0, 255, 10, 13, 92, 47];
    let mut storage = MemoryStorage::default();
    let uploader = Uploader::new("images");
    let stored = uploader
        .store(&mut storage, &UploadedFile::new("photo.png", data.clone()))
        .unwrap();
    assert_eq!(stored.url, "/uploads/images/photo.png");
    assert_eq!(storage.retrieve("images/photo.png"), Some(data.as_slice()));
}

#[test]
fn uploader_error_display_and_error_trait_are_usable() {
    let cases = [
        (UploaderError::EmptyFilename, "filename is empty"),
        (UploaderError::InvalidFilename, "filename is not safe"),
        (UploaderError::EmptyFile, "file has no bytes"),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
        let boxed: Box<dyn std::error::Error> = Box::new(error);
        assert_eq!(boxed.to_string(), expected);
    }
}
