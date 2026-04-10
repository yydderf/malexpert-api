use rocket::fs::TempFile;
use rocket::http::Status;
use rocket::form::Form;
use std::path::{Path, PathBuf};
use std::{io::Read, fs::{self, File}};

use crate::domain::sample::Sample;
use crate::domain::bininfo::BinaryKind;
use crate::domain::json::samples::upload::UploadResp;
use crate::api::response::APIResponse;
use tracing::error;

fn upload_preprocess() -> Result<(String, PathBuf), Status> {
    let sample = Sample::create();

    fs::create_dir_all(&sample.dir)
        .map_err(|e| {
            error!("Failed to create directory for sample {}: {}", sample.id, e);
            Status::InternalServerError
        })?;

    Ok((sample.id, sample.binpath))
}

fn lazy_validate_binary(path: impl AsRef<Path>) -> std::io::Result<BinaryKind> {
    let mut f = File::open(path)?;
    let mut buf = [0u8; 4];
    f.read_exact(&mut buf)?;

    // Object::Elf | Object::PE | Object::Mach
    Ok(match buf {
        [0x7F, b'E', b'L', b'F'] => BinaryKind::Elf,
        [b'M', b'Z', ..]         => BinaryKind::PE,
        [0xFE, 0xED, 0xFA, 0xCE] |
        [0xCE, 0xFA, 0xED, 0xFE] |
        [0xFE, 0xED, 0xFA, 0xCF] |
        [0xCF, 0xFA, 0xED, 0xFE] => BinaryKind::Mach,
        _ => BinaryKind::Unknown,
    })
}

#[post("/upload/form", data = "<file>")]
pub async fn upload_binary_form(mut file: Form<TempFile<'_>>) -> APIResponse<UploadResp> {
    if file.len() == 0 {
        return APIResponse::err_bad_request("Empty Upload", "Please try again");
    }

    let tmp_path = match file.path() {
        Some(p) => p,
        None => {
            error!("uploaded file not found");
            return APIResponse::err_internal("Internal Server Error", "Please try again later")
        }
    };

    match lazy_validate_binary(tmp_path) {
        Ok(BinaryKind::Elf | BinaryKind::PE | BinaryKind::Mach) => {}
        Ok(_) | Err(_) => {
            error!("unsupported file type");
            return APIResponse::err_unsupported("Unsupported File Type", "Please upload a valid ELF/PE binary")
        }
    }

    let (sample_id, sample_path) = match upload_preprocess() {
        Ok(v) => v,
        Err(_) => {
            error!("failed to preprocess uploaded file");
            return APIResponse::err_internal("Internal Server Error", "Please try again later")
        }
    };

    // if file.persist_to(&sample_path).await.is_err() {
    if let Err(e) = file.persist_to(&sample_path).await {
        error!("failed to persist file to {:?}: {:?}", sample_path, e);
        return APIResponse::err_internal("Internal Server Error", "Please try again later");
    }

    APIResponse::ok(UploadResp { sample_id })
}


// #[post("/upload/raw", data = "<data>")]
// pub async fn upload_binary_raw(data: Data<'_>) -> Result<Status, Status> {
//     // interact w/ curl:
//     // curl -XPOST -H "Content-Type: application/octet-stream"
//     // --data-binary <file> <url>
// }

