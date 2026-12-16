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
        "r_s_m_.pdf"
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
