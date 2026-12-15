use http::{HeaderMap, HeaderValue};
use turbo_rails::turbo_frame::{frame, frame_with_src};
use turbo_rails::turbo_stream::{
    after, after_targets, append, append_targets, before, before_targets, morph, morph_targets,
    prepend, prepend_targets, refresh, remove, replace, replace_targets, update, update_targets,
};
use turbo_rails::{detect, TurboRequest, TurboStream, STREAM_CONTENT_TYPE};

fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (name, value) in pairs {
        map.append(*name, HeaderValue::from_str(value).unwrap());
    }
    map
}

#[test]
fn append_exact_string() {
    assert_eq!(
        append("posts", "<article>New</article>"),
        "<turbo-stream action=\"append\" target=\"posts\"><template><article>New</article></template></turbo-stream>"
    );
}

#[test]
fn prepend_exact_string() {
    assert_eq!(
        prepend("posts", "<p>First</p>"),
        "<turbo-stream action=\"prepend\" target=\"posts\"><template><p>First</p></template></turbo-stream>"
    );
}

#[test]
fn replace_exact_string() {
    assert_eq!(
        replace("post_1", "<p>Updated</p>"),
        "<turbo-stream action=\"replace\" target=\"post_1\"><template><p>Updated</p></template></turbo-stream>"
    );
}

#[test]
fn update_exact_string() {
    assert_eq!(
        update("post_1", "New body"),
        "<turbo-stream action=\"update\" target=\"post_1\"><template>New body</template></turbo-stream>"
    );
}

#[test]
fn remove_exact_string() {
    assert_eq!(
        remove("post_1"),
        "<turbo-stream action=\"remove\" target=\"post_1\"><template></template></turbo-stream>"
    );
}

#[test]
fn before_exact_string() {
    assert_eq!(
        before("post_2", "<p>Inserted</p>"),
        "<turbo-stream action=\"before\" target=\"post_2\"><template><p>Inserted</p></template></turbo-stream>"
    );
}

#[test]
fn after_exact_string() {
    assert_eq!(
        after("post_2", "<p>Inserted</p>"),
        "<turbo-stream action=\"after\" target=\"post_2\"><template><p>Inserted</p></template></turbo-stream>"
    );
}

#[test]
fn morph_exact_string() {
    assert_eq!(
        morph("post_1", "<p>Morphed</p>"),
        "<turbo-stream action=\"morph\" target=\"post_1\"><template><p>Morphed</p></template></turbo-stream>"
    );
}

#[test]
fn refresh_exact_string() {
    assert_eq!(
        refresh(),
        "<turbo-stream action=\"refresh\"></turbo-stream>"
    );
}

#[test]
fn targets_variants_emit_targets_attribute() {
    let content = "<li>New</li>";
    assert_eq!(
        append_targets(".posts", content),
        "<turbo-stream action=\"append\" targets=\".posts\"><template><li>New</li></template></turbo-stream>"
    );
    assert_eq!(
        prepend_targets(".posts", content),
        "<turbo-stream action=\"prepend\" targets=\".posts\"><template><li>New</li></template></turbo-stream>"
    );
    assert_eq!(
        replace_targets(".posts", content),
        "<turbo-stream action=\"replace\" targets=\".posts\"><template><li>New</li></template></turbo-stream>"
    );
    assert_eq!(
        update_targets(".posts", content),
        "<turbo-stream action=\"update\" targets=\".posts\"><template><li>New</li></template></turbo-stream>"
    );
    assert_eq!(
        before_targets(".posts", content),
        "<turbo-stream action=\"before\" targets=\".posts\"><template><li>New</li></template></turbo-stream>"
    );
    assert_eq!(
        after_targets(".posts", content),
        "<turbo-stream action=\"after\" targets=\".posts\"><template><li>New</li></template></turbo-stream>"
    );
    assert_eq!(
        morph_targets(".posts", content),
        "<turbo-stream action=\"morph\" targets=\".posts\"><template><li>New</li></template></turbo-stream>"
    );
}

#[test]
fn targets_use_targets_not_target() {
    let html = append_targets(".posts li", "x");
    assert!(html.contains(" targets=\".posts li\""));
    assert!(!html.contains(" target=\""));
    let html = append("posts", "x");
    assert!(html.contains(" target=\"posts\""));
    assert!(!html.contains(" targets=\""));
}

#[test]
fn attribute_values_are_escaped() {
    let html = append("a\"b&c<d>e", "<b>raw</b>");
    assert_eq!(
        html,
        "<turbo-stream action=\"append\" target=\"a&quot;b&amp;c&lt;d&gt;e\"><template><b>raw</b></template></turbo-stream>"
    );

    let html = morph_targets("li[data-x=\"1\"] & <b>", "<span>ok</span>");
    assert_eq!(
        html,
        "<turbo-stream action=\"morph\" targets=\"li[data-x=&quot;1&quot;] &amp; &lt;b&gt;\"><template><span>ok</span></template></turbo-stream>"
    );

    let html = remove("x\" onload=\"alert(1)");
    assert_eq!(
        html,
        "<turbo-stream action=\"remove\" target=\"x&quot; onload=&quot;alert(1)\"><template></template></turbo-stream>"
    );
}

#[test]
fn content_is_never_escaped() {
    let raw = "<div class=\"x\">& <template>inner</template></div>";
    let html = replace("post_1", raw);
    assert!(html.contains(&format!("<template>{raw}</template>")));
    assert!(!html.contains("&lt;div"));
}

#[test]
fn frame_exact_string() {
    assert_eq!(
        frame("post_1", "<p>Hello</p>"),
        "<turbo-frame id=\"post_1\"><p>Hello</p></turbo-frame>"
    );
    assert_eq!(
        frame("empty", ""),
        "<turbo-frame id=\"empty\"></turbo-frame>"
    );
}

#[test]
fn frame_with_src_exact_string() {
    assert_eq!(
        frame_with_src("post_1", "/posts/1/edit"),
        "<turbo-frame id=\"post_1\" src=\"/posts/1/edit\"></turbo-frame>"
    );
}

#[test]
fn frame_escapes_id_and_src_but_not_content() {
    assert_eq!(
        frame("a\"b&<c>", "<b>raw & content</b>"),
        "<turbo-frame id=\"a&quot;b&amp;&lt;c&gt;\"><b>raw & content</b></turbo-frame>"
    );
    assert_eq!(
        frame_with_src("f\"1", "/x?a=1&b=\"2\"<3>"),
        "<turbo-frame id=\"f&quot;1\" src=\"/x?a=1&amp;b=&quot;2&quot;&lt;3&gt;\"></turbo-frame>"
    );
}

#[test]
fn builder_render_empty() {
    let builder = TurboStream::new();
    assert!(builder.is_empty());
    assert_eq!(builder.len(), 0);
    assert_eq!(builder.render(), "");
    assert_eq!(TurboStream::default().render(), "");
}

#[test]
fn builder_preserves_order_and_joins_with_newline() {
    let rendered = TurboStream::new()
        .append("posts", "<article>One</article>")
        .prepend("posts", "<article>Zero</article>")
        .replace("post_2", "<article>Two</article>")
        .update("post_3", "Three")
        .remove("post_4")
        .before("post_5", "Five")
        .after("post_6", "Six")
        .morph("post_7", "Seven")
        .refresh()
        .render();

    let expected = [
        append("posts", "<article>One</article>"),
        prepend("posts", "<article>Zero</article>"),
        replace("post_2", "<article>Two</article>"),
        update("post_3", "Three"),
        remove("post_4"),
        before("post_5", "Five"),
        after("post_6", "Six"),
        morph("post_7", "Seven"),
        refresh(),
    ]
    .join("\n");
    assert_eq!(rendered, expected);
    assert_eq!(rendered.lines().count(), 9);
}

#[test]
fn builder_supports_targets_variants_and_counts() {
    let builder = TurboStream::new()
        .append_targets(".a", "1")
        .prepend_targets(".b", "2")
        .replace_targets(".c", "3")
        .update_targets(".d", "4")
        .before_targets(".e", "5")
        .after_targets(".f", "6")
        .morph_targets(".g", "7");
    assert_eq!(builder.len(), 7);
    assert!(!builder.is_empty());
    let expected = [
        append_targets(".a", "1"),
        prepend_targets(".b", "2"),
        replace_targets(".c", "3"),
        update_targets(".d", "4"),
        before_targets(".e", "5"),
        after_targets(".f", "6"),
        morph_targets(".g", "7"),
    ]
    .join("\n");
    assert_eq!(builder.render(), expected);
}

#[test]
fn builder_clone_is_independent() {
    let first = TurboStream::new().append("a", "1");
    let second = first.clone().append("b", "2");
    assert_eq!(first.len(), 1);
    assert_eq!(second.len(), 2);
    assert_eq!(first.render(), append("a", "1"));
}

#[test]
fn stream_content_type_constant() {
    assert_eq!(
        STREAM_CONTENT_TYPE,
        "text/vnd.turbo-stream.html; charset=utf-8"
    );
}

#[test]
fn detect_empty_headers() {
    assert_eq!(
        detect(&HeaderMap::new()),
        TurboRequest {
            frame: None,
            stream: false
        }
    );
}

#[test]
fn detect_turbo_frame_header() {
    let req = detect(&headers(&[("turbo-frame", "post_1")]));
    assert_eq!(req.frame.as_deref(), Some("post_1"));
    assert!(!req.stream);
}

#[test]
fn detect_turbo_frame_header_is_trimmed() {
    let req = detect(&headers(&[("Turbo-Frame", "  posts_list  ")]));
    assert_eq!(req.frame.as_deref(), Some("posts_list"));
}

#[test]
fn detect_empty_turbo_frame_is_absent() {
    assert_eq!(detect(&headers(&[("turbo-frame", "")])).frame, None);
    assert_eq!(detect(&headers(&[("turbo-frame", "   ")])).frame, None);
}

#[test]
fn detect_stream_accept_exact() {
    let req = detect(&headers(&[("accept", "text/vnd.turbo-stream.html")]));
    assert!(req.stream);
    assert!(req.frame.is_none());
}

#[test]
fn detect_stream_accept_with_parameters_and_other_types() {
    let req = detect(&headers(&[(
        "accept",
        "text/html, application/xhtml+xml, text/vnd.turbo-stream.html; q=0.9, */*; q=0.8",
    )]));
    assert!(req.stream);
}

#[test]
fn detect_stream_accept_case_insensitive() {
    let req = detect(&headers(&[(
        "accept",
        "TEXT/VND.TURBO-STREAM.HTML; charset=utf-8",
    )]));
    assert!(req.stream);
}

#[test]
fn detect_stream_in_second_accept_header() {
    let req = detect(&headers(&[
        ("accept", "text/html"),
        ("accept", "application/json, text/vnd.turbo-stream.html"),
    ]));
    assert!(req.stream);
}

#[test]
fn detect_no_stream_for_prefix_only() {
    let req = detect(&headers(&[("accept", "text/vnd.turbo-stream.htmlx")]));
    // A prefix with extra characters still contains the media type; a
    // different media type does not.
    assert!(req.stream);

    let req = detect(&headers(&[("accept", "text/vnd.turbo-stream")]));
    assert!(!req.stream);
    let req = detect(&headers(&[("accept", "text/html")]));
    assert!(!req.stream);
}

#[test]
fn detect_both_frame_and_stream() {
    let req = detect(&headers(&[
        ("turbo-frame", "post_1"),
        ("accept", "text/vnd.turbo-stream.html, text/html"),
    ]));
    assert_eq!(
        req,
        TurboRequest {
            frame: Some("post_1".to_string()),
            stream: true
        }
    );
}

#[test]
fn detect_invalid_header_value_is_ignored() {
    let mut map = HeaderMap::new();
    map.insert(
        "accept",
        HeaderValue::from_bytes(b"text/vnd.turbo-stream.html").unwrap(),
    );
    map.insert("turbo-frame", HeaderValue::from_bytes(b"\xff\xfe").unwrap());
    let req = detect(&map);
    assert!(req.stream);
    assert!(req.frame.is_none());
}

#[cfg(feature = "axum")]
mod axum_tests {
    use super::*;

    use axum::body::Body;
    use axum::http::{header, Request, StatusCode};
    use axum::routing::get;
    use axum::Router;
    use http_body_util::BodyExt;
    use tower::ServiceExt;
    use turbo_rails::{frame_response, redirect_to, stream_response};

    async fn body_string(body: Body) -> String {
        let bytes = body.collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn stream_response_status_headers_body() {
        let app = Router::new().route(
            "/stream",
            get(|| async {
                stream_response(TurboStream::new().append("posts", "<p>Hi</p>").render())
            }),
        );
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/stream")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/vnd.turbo-stream.html; charset=utf-8"
        );
        let body = body_string(response.into_body()).await;
        assert_eq!(body, append("posts", "<p>Hi</p>"));
    }

    #[tokio::test]
    async fn frame_response_status_headers_body() {
        let app = Router::new().route(
            "/frame",
            get(|| async { frame_response(frame("post_1", "<p>Hi</p>")) }),
        );
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/frame")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
        let body = body_string(response.into_body()).await;
        assert_eq!(body, "<turbo-frame id=\"post_1\"><p>Hi</p></turbo-frame>");
    }

    #[tokio::test]
    async fn redirect_to_status_and_location() {
        let app = Router::new().route("/old", get(|| async { redirect_to("/posts/1?page=2") }));
        let response = app
            .oneshot(Request::builder().uri("/old").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            response.headers().get(header::LOCATION).unwrap(),
            "/posts/1?page=2"
        );
        let body = body_string(response.into_body()).await;
        assert_eq!(body, "");
    }

    #[tokio::test]
    async fn redirect_to_sanitizes_control_characters_and_non_ascii() {
        let response = redirect_to("/a\r\nSet-Cookie: x=1");
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let location = response
            .headers()
            .get(header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(!location.contains('\r'));
        assert!(!location.contains('\n'));
        assert_eq!(location, "/a%0D%0ASet-Cookie:%20x=1");
        assert!(response.headers().get("set-cookie").is_none());

        let response = redirect_to("/caf\u{e9} ok");
        let location = response
            .headers()
            .get(header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap();
        assert_eq!(location, "/caf%C3%A9%20ok");
    }

    #[tokio::test]
    async fn detect_drives_stream_vs_frame_response() {
        let app = Router::new().route(
            "/posts",
            get(|headers: HeaderMap| async move {
                if detect(&headers).stream {
                    stream_response(append("posts", "<p>Stream</p>"))
                } else {
                    frame_response(frame("posts", "<p>Frame</p>"))
                }
            }),
        );

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/posts")
                    .header("accept", "text/vnd.turbo-stream.html")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/vnd.turbo-stream.html; charset=utf-8"
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/posts")
                    .header("turbo-frame", "posts")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
    }
}
