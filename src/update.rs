use serde::Deserialize;
use zip::ZipArchive;

mod offer;

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Asset>,
}

pub struct PendingUpdate {
    download_url: String,
    pub header_text: String,
    pub date: String,
    pub body: String,
}

pub fn find_update(beta_enabled: bool) -> Option<PendingUpdate> {
    let response = match minreq::get(offer::RELEASES_URL)
        .with_header("Accept", "application/json")
        .with_header("User-Agent", "ARCropolis")
        .send()
    {
        Ok(response) => response,
        Err(error) => {
            error!("Failed to check for updates: {:?}", error);
            return None;
        },
    };
    if response.status_code != 200 {
        error!("Failed to check for updates: HTTP {}", response.status_code);
        return None;
    }
    let releases: Vec<Release> = match serde_json::from_slice(response.as_bytes()) {
        Ok(releases) => releases,
        Err(error) => {
            error!("Failed to parse release list: {:?}", error);
            return None;
        },
    };
    let listed: Vec<_> = releases.iter().map(|release| offer::Listed {
        tag: &release.tag_name,
        draft: release.draft,
        prerelease: release.prerelease,
        installable: release.assets.iter().any(|asset| asset.name == offer::UPDATE_ASSET),
    }).collect();
    let selected = offer::newest_offer(env!("CARGO_PKG_VERSION"), crate::FORK_RELEASE, &listed, beta_enabled)?;
    let release = releases.into_iter().nth(selected)?;
    let asset = release.assets.into_iter().find(|asset| asset.name == offer::UPDATE_ASSET)?;
    let date = release.published_at.as_deref()
        .and_then(|published_at| {
            let mut parts = published_at.split('-');
            let year = parts.next()?;
            let month = parts.next()?;
            let day = parts.next()?.get(..2)?;
            Some(format!("{}/{}/{}", month, day, year))
        })
        .unwrap_or_default();
    let header_text = format!(
        "{} ({})",
        release.tag_name.trim_start_matches('v'),
        release.name.unwrap_or_default()
    );
    Some(PendingUpdate {
        download_url: asset.browser_download_url,
        header_text,
        date,
        body: release.body.unwrap_or_default(),
    })
}

pub fn install(update: PendingUpdate) -> bool {
    let response = match minreq::get(&update.download_url)
        .with_header("User-Agent", "ARCropolis")
        .send()
    {
        Ok(response) if response.status_code == 200 => response,
        Ok(response) => {
            error!("Failed to download update: HTTP {}", response.status_code);
            return false;
        },
        Err(error) => {
            error!("Failed to download update: {:?}", error);
            return false;
        },
    };
    let mut zip = match ZipArchive::new(std::io::Cursor::new(response.into_bytes())) {
        Ok(zip) => zip,
        Err(error) => {
            error!("Failed to parse zip data: {:?}", error);
            return false;
        },
    };
    if let Err(error) = zip.extract("sd:/") {
        panic!("ARCropolis failed to extract update ZIP. Reason: {:?}", error);
    }
    unsafe { skyline::nn::oe::RequestToRelaunchApplication() }
}
