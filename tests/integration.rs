extern crate httpdirectory;
use httpdirectory::httpdirectory::HttpDirectory;

use httpmock::prelude::*;
mod common;

#[tokio::test]
async fn test_empty_200_status() {
    // Start a lightweight mock server.
    let server = MockServer::start();
    let url = server.url("/hello");

    let mock = server.mock(|when, then| {
        when.path("/hello");
        then.status(200);
    });

    let httpdir = match HttpDirectory::new(&url, None).await {
        Ok(httpdir) => httpdir,
        Err(e) => panic!("{e}"),
    };

    assert!(httpdir.is_empty());
    mock.assert();
}

#[tokio::test]
async fn test_empty_404_status() {
    // Start a lightweight mock server.
    let server = MockServer::start();
    let url = server.url("/hello");

    let mock = server.mock(|when, then| {
        when.path("/hello");
        then.status(404);
    });

    match HttpDirectory::new(&url, None).await {
        Ok(httpdir) => panic!("This test should return an Error. We got {httpdir:?}"),
        Err(e) => assert_eq!(e.to_string(), format!("Error retrieving content from '{url}': 404 Not Found")),
    };

    mock.assert();
}

/// Tests <table> tag
#[tokio::test]
pub async fn test_debian_example() {
    common::table::run_debian_example().expect("this test should not fail");
    common::table::mock_debian_example().await.expect("this test should not fail");
}

/// Tests <table> tag with another format
#[tokio::test]
async fn test_old_bsd_example() {
    common::table::run_first_old_bsd_example().expect("this test should not fail");
    common::table::run_second_old_bsd_example().expect("this test should not fail");
    common::table::mock_old_bsd_example().await.expect("this test should not fail");
}

/// Tests <pre> tag with other formatted columns
#[tokio::test]
async fn test_bsd_example() {
    common::pre::run_bsd_example().expect("this test should not fail");
    common::pre::mock_bsd_example().await.expect("this test should not fail");
}

#[tokio::test]
async fn test_pre_img_example() {
    common::pre::run_pre_img_example().expect("this test should not fail");
    common::pre::mock_pre_img_example().await.expect("this test should not fail");
}

#[tokio::test]
async fn test_debian_archive_trafficmanager_net() {
    common::traffic_manager::run_debian_archive_trafficmanager_net().expect("this test should not fail");
    common::traffic_manager::mock_debian_archive_trafficmanager_net().await.expect("this test should not fail");
}

#[tokio::test]
async fn test_debian_h5ai() {
    common::h5ai::run_debian_h5ai().expect("this test should not fail");
    common::h5ai::mock_debian_h5ai().await.expect("this test should not fail");
}

#[tokio::test]
async fn test_debian_ul() {
    common::ul::run_debian_ul().expect("this test should not fail");
    common::ul::mock_debian_ul().await.expect("this test should not fail");
}

#[tokio::test]
async fn test_debian_snt() {
    common::snt::run_debian_snt().expect("this test should not fail");
    common::snt::mock_debian_snt().await.expect("this test should not fail");
}

#[tokio::test]
async fn test_stil_demo() {
    common::stil::run_stil_demo().expect("this test should not fail");
    common::stil::mock_stil_demo().await.expect("this test should not fail");
}

#[tokio::test]
async fn test_self_miniserve() {
    common::miniserve::run_self_miniserve().expect("this test should not fail");
    common::miniserve::mock_self_miniserve().await.expect("this test should not fail");
}
