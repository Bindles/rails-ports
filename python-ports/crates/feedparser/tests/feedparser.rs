use feedparser::{parse, Enclosure, Entry, FeedError, FeedType};

fn rss_item_pub_date(date: &str) -> Option<String> {
    let xml = format!(
        r#"<rss version="2.0"><channel><item><title>t</title><pubDate>{date}</pubDate></item></channel></rss>"#
    );
    let feed = parse(&xml).unwrap();
    feed.entries[0]
        .published
        .as_ref()
        .map(chrono::DateTime::to_rfc3339)
}

fn atom_updated(date: &str) -> Option<String> {
    let xml = format!(
        r#"<feed xmlns="http://www.w3.org/2005/Atom"><entry><title>t</title><updated>{date}</updated></entry></feed>"#
    );
    let feed = parse(&xml).unwrap();
    feed.entries[0]
        .updated
        .as_ref()
        .map(chrono::DateTime::to_rfc3339)
}

#[test]
fn full_rss2_document() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- a comment before the root -->
<?some-pi ignore me?>
<rss version="2.0"
     xmlns:content="http://purl.org/rss/1.0/modules/content/"
     xmlns:dc="http://purl.org/dc/elements/1.1/"
     xmlns:atom="http://www.w3.org/2005/Atom">
  <channel>
    <title>  Rust News  </title>
    <atom:link rel="self" href="https://example.com/feed.xml"/>
    <link>https://example.com/</link>
    <description>News &amp; notes about Rust</description>
    <language>en-us</language>
    <pubDate>Tue, 10 Jun 2003 04:00:00 GMT</pubDate>
    <lastBuildDate>Wed, 11 Jun 2003 12:30:00 +0200</lastBuildDate>
    <managingEditor>editor@example.com (Ed)</managingEditor>
    <category>Rust</category>
    <category>Programming</category>
    <!-- comment inside channel -->
    <item>
      <title>Release day</title>
      <link>https://example.com/release</link>
      <description><![CDATA[<p>Hello &amp; welcome</p>]]></description>
      <content:encoded><![CDATA[<div>Full <b>text</b></div>]]></content:encoded>
      <guid isPermaLink="false">post-1</guid>
      <pubDate>Tue, 10 Jun 2003 04:00:00 EST</pubDate>
      <dc:creator>Jane Doe</dc:creator>
      <author>jane@example.com</author>
      <category>Releases</category>
      <enclosure url='https://cdn.example.com/audio.mp3' type='audio/mpeg' length='12345'/>
    </item>
    <item>
      <title>Second &lt;post&gt;</title>
      <description>Short &amp; sweet &#65; &#x1F600;</description>
      <guid>post-2</guid>
      <pubDate>not a date</pubDate>
    </item>
  </channel>
</rss>"#;

    let feed = parse(xml).unwrap();
    assert_eq!(feed.feed_type, FeedType::Rss2);
    assert_eq!(feed.title.as_deref(), Some("Rust News"));
    assert_eq!(feed.link.as_deref(), Some("https://example.com/"));
    assert_eq!(feed.description.as_deref(), Some("News & notes about Rust"));
    assert_eq!(feed.language.as_deref(), Some("en-us"));
    assert_eq!(
        feed.published.unwrap().to_rfc3339(),
        "2003-06-10T04:00:00+00:00"
    );
    assert_eq!(
        feed.updated.unwrap().to_rfc3339(),
        "2003-06-11T10:30:00+00:00"
    );
    assert_eq!(feed.authors, vec!["editor@example.com (Ed)"]);
    assert_eq!(feed.categories, vec!["Rust", "Programming"]);
    assert_eq!(feed.entries.len(), 2);

    let first = &feed.entries[0];
    assert_eq!(first.title.as_deref(), Some("Release day"));
    assert_eq!(first.link.as_deref(), Some("https://example.com/release"));
    // CDATA is literal: entities inside it are not decoded.
    assert_eq!(first.summary.as_deref(), Some("<p>Hello &amp; welcome</p>"));
    assert_eq!(
        first.content.as_deref(),
        Some("<div>Full <b>text</b></div>")
    );
    assert_eq!(first.id.as_deref(), Some("post-1"));
    assert_eq!(
        first.published.unwrap().to_rfc3339(),
        "2003-06-10T09:00:00+00:00"
    );
    assert_eq!(
        first.updated.unwrap().to_rfc3339(),
        "2003-06-10T09:00:00+00:00"
    );
    assert_eq!(first.authors, vec!["Jane Doe", "jane@example.com"]);
    assert_eq!(first.categories, vec!["Releases"]);
    assert_eq!(
        first.enclosures,
        vec![Enclosure {
            url: "https://cdn.example.com/audio.mp3".to_owned(),
            mime_type: Some("audio/mpeg".to_owned()),
            length: Some(12345),
        }]
    );

    let second = &feed.entries[1];
    assert_eq!(second.title.as_deref(), Some("Second <post>"));
    assert_eq!(second.summary.as_deref(), Some("Short & sweet A 😀"));
    assert_eq!(second.link, None);
    assert_eq!(second.content, None);
    assert_eq!(second.id.as_deref(), Some("post-2"));
    assert_eq!(second.published, None);
    assert_eq!(second.updated, None);
    assert!(second.authors.is_empty());
    assert!(second.categories.is_empty());
    assert!(second.enclosures.is_empty());
}

#[test]
fn rss_empty_channel_and_minimal_item() {
    let empty = parse(r#"<rss version="2.0"><channel></channel></rss>"#).unwrap();
    assert_eq!(empty.feed_type, FeedType::Rss2);
    assert_eq!(empty.title, None);
    assert_eq!(empty.link, None);
    assert_eq!(empty.description, None);
    assert_eq!(empty.language, None);
    assert_eq!(empty.updated, None);
    assert_eq!(empty.published, None);
    assert!(empty.authors.is_empty());
    assert!(empty.categories.is_empty());
    assert!(empty.entries.is_empty());

    let self_closing = parse(r#"<rss version="2.0"><channel/></rss>"#).unwrap();
    assert_eq!(self_closing, empty);

    let feed = parse(
        r#"<rss version="2.0"><channel><item><title>Only a title</title></item></channel></rss>"#,
    )
    .unwrap();
    assert_eq!(
        feed.entries,
        vec![Entry {
            title: Some("Only a title".to_owned()),
            ..Entry::default()
        }]
    );
}

#[test]
fn rss_enclosure_edge_cases() {
    let xml = r#"<rss version="2.0"><channel>
      <item>
        <enclosure url="https://example.com/a.mp3"/>
        <enclosure url="  https://example.com/b.ogg  " type="audio/ogg" length="not-a-number"/>
        <enclosure type="audio/mpeg" length="10"/>
        <enclosure url="" type="audio/mpeg"/>
        <enclosure url="https://example.com/c.wav" type="" length=""/>
      </item>
    </channel></rss>"#;
    let feed = parse(xml).unwrap();
    assert_eq!(
        feed.entries[0].enclosures,
        vec![
            Enclosure {
                url: "https://example.com/a.mp3".to_owned(),
                mime_type: None,
                length: None,
            },
            Enclosure {
                url: "https://example.com/b.ogg".to_owned(),
                mime_type: Some("audio/ogg".to_owned()),
                length: None,
            },
            Enclosure {
                url: "https://example.com/c.wav".to_owned(),
                mime_type: None,
                length: None,
            },
        ]
    );
}

#[test]
fn rss_guid_permalink_attribute_is_ignored_and_first_values_win() {
    let xml = r#"<rss version="2.0"><channel>
      <title>  First  </title>
      <title>Second</title>
      <category> </category>
      <item>
        <guid isPermaLink="false">  guid-1  </guid>
        <title>One</title>
        <title>Two</title>
        <author> </author>
        <author>real@example.com</author>
      </item>
    </channel></rss>"#;
    let feed = parse(xml).unwrap();
    assert_eq!(feed.title.as_deref(), Some("First"));
    assert_eq!(feed.categories, Vec::<String>::new());
    let item = &feed.entries[0];
    assert_eq!(item.id.as_deref(), Some("guid-1"));
    assert_eq!(item.title.as_deref(), Some("One"));
    assert_eq!(item.authors, vec!["real@example.com"]);
}

#[test]
fn rss_channel_link_is_text_not_atom_self_link() {
    let xml = r#"<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom"><channel>
      <atom:link rel="self" href="https://example.com/feed.xml"/>
      <title>No text link</title>
    </channel></rss>"#;
    let feed = parse(xml).unwrap();
    assert_eq!(feed.link, None);

    let xml = r#"<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom"><channel>
      <atom:link rel="self" href="https://example.com/feed.xml"/>
      <atom:link rel="hub" href="https://hub.example.com/"/>
      <link> <![CDATA[https://example.com/]]> </link>
    </channel></rss>"#;
    let feed = parse(xml).unwrap();
    assert_eq!(feed.link.as_deref(), Some("https://example.com/"));
}

#[test]
fn xml_entities_and_numeric_references() {
    let xml = r#"<rss version="2.0"><channel><title>&amp; &lt; &gt; &quot; &apos; &#65; &#x1F600; &#X42; &#0067;</title></channel></rss>"#;
    let feed = parse(xml).unwrap();
    assert_eq!(feed.title.as_deref(), Some("& < > \" ' A 😀 B C"));
}

#[test]
fn text_nodes_and_cdata_are_merged_and_trimmed() {
    let xml = "<rss version=\"2.0\"><channel><title>Hello <![CDATA[<b>World</b>]]> &amp; all</title><description> \n\t  </description></channel></rss>";
    let feed = parse(xml).unwrap();
    assert_eq!(feed.title.as_deref(), Some("Hello <b>World</b> & all"));
    assert_eq!(feed.description, None);
}

#[test]
fn unknown_named_entities_and_bare_ampersands_stay_literal() {
    let xml = r#"<rss version="2.0"><channel><title>Fish &nbsp; Chips & more; A&B</title><description>&unknown; &#x1F600;</description></channel></rss>"#;
    let feed = parse(xml).unwrap();
    assert_eq!(feed.title.as_deref(), Some("Fish &nbsp; Chips & more; A&B"));
    assert_eq!(feed.description.as_deref(), Some("&unknown; 😀"));
}

#[test]
fn escaped_html_in_rss_description_is_kept_as_text() {
    let xml = r#"<rss version="2.0"><channel><item>
      <description>&lt;p&gt;Hi &amp;amp; bye&lt;/p&gt;</description>
      <content:encoded>&lt;div class="x"&gt;Body &lt;b&gt;bold&lt;/b&gt;&lt;/div&gt;</content:encoded>
    </item></channel></rss>"#;
    let feed = parse(xml).unwrap();
    assert_eq!(
        feed.entries[0].summary.as_deref(),
        Some("<p>Hi &amp; bye</p>")
    );
    assert_eq!(
        feed.entries[0].content.as_deref(),
        Some("<div class=\"x\">Body <b>bold</b></div>")
    );
}

#[test]
fn invalid_numeric_references_are_errors() {
    for bad in [
        "&#xZZ;",
        "&#;",
        "&#x;",
        "&#0;",
        "&#xD800;",
        "&#99999999999;",
        "&#x110000;",
    ] {
        let xml = format!(r#"<rss version="2.0"><channel><title>{bad}</title></channel></rss>"#);
        let err = parse(&xml).unwrap_err();
        assert!(
            matches!(err, FeedError::MalformedXml(_)),
            "{bad} gave {err:?}"
        );
    }
}

#[test]
fn full_atom10_document() {
    let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xml:lang="en">
  <title type="text">Example Atom</title>
  <subtitle>An &lt;em&gt;example&lt;/em&gt; feed</subtitle>
  <link rel="self" href="https://example.com/atom.xml"/>
  <link rel="alternate" type="text/html" href="https://example.com/?a=1&amp;b=2"/>
  <link rel="hub" href="https://hub.example.com/"/>
  <updated>2026-12-15T09:30:00.123+02:00</updated>
  <author><name>Feed Author</name><email>feed@example.com</email></author>
  <category term="tech"/>
  <category term=" rust "/>
  <entry>
    <title type="html"><![CDATA[<b>Entry</b> one]]></title>
    <link rel="self" href="https://example.com/entries/1"/>
    <link rel="alternate" href="https://example.com/entries/1.html"/>
    <link rel="enclosure" href="https://example.com/1.mp3" type="audio/mpeg" length="2048"/>
    <id>tag:example.com,2026:entry-1</id>
    <published>2026-12-14T08:00:00Z</published>
    <updated>2026-12-15T07:30:00Z</updated>
    <summary type="html">&lt;p&gt;Summary &amp;amp; more&lt;/p&gt;</summary>
    <content type="html"><![CDATA[<p>Body <em>here</em></p>]]></content>
    <author><name>Alice</name></author>
    <author>Bob</author>
    <category term="news"/>
  </entry>
  <entry>
    <title>No dates</title>
    <content src="https://example.com/external"/>
    <link rel="self" href="https://example.com/entries/2"/>
    <updated>2026-12-15T07:30:00</updated>
  </entry>
</feed>"#;

    let feed = parse(xml).unwrap();
    assert_eq!(feed.feed_type, FeedType::Atom10);
    assert_eq!(feed.title.as_deref(), Some("Example Atom"));
    assert_eq!(
        feed.description.as_deref(),
        Some("An <em>example</em> feed")
    );
    assert_eq!(feed.link.as_deref(), Some("https://example.com/?a=1&b=2"));
    assert_eq!(feed.language.as_deref(), Some("en"));
    assert_eq!(
        feed.updated.unwrap().to_rfc3339(),
        "2026-12-15T07:30:00.123+00:00"
    );
    assert_eq!(feed.published, None);
    assert_eq!(feed.authors, vec!["Feed Author"]);
    assert_eq!(feed.categories, vec!["tech", "rust"]);
    assert_eq!(feed.entries.len(), 2);

    let first = &feed.entries[0];
    assert_eq!(first.title.as_deref(), Some("<b>Entry</b> one"));
    assert_eq!(
        first.link.as_deref(),
        Some("https://example.com/entries/1.html")
    );
    assert_eq!(first.summary.as_deref(), Some("<p>Summary &amp; more</p>"));
    assert_eq!(first.content.as_deref(), Some("<p>Body <em>here</em></p>"));
    assert_eq!(first.id.as_deref(), Some("tag:example.com,2026:entry-1"));
    assert_eq!(
        first.published.unwrap().to_rfc3339(),
        "2026-12-14T08:00:00+00:00"
    );
    assert_eq!(
        first.updated.unwrap().to_rfc3339(),
        "2026-12-15T07:30:00+00:00"
    );
    assert_eq!(first.authors, vec!["Alice", "Bob"]);
    assert_eq!(first.categories, vec!["news"]);
    assert_eq!(
        first.enclosures,
        vec![Enclosure {
            url: "https://example.com/1.mp3".to_owned(),
            mime_type: Some("audio/mpeg".to_owned()),
            length: Some(2048),
        }]
    );

    let second = &feed.entries[1];
    assert_eq!(second.title.as_deref(), Some("No dates"));
    assert_eq!(second.link, None, "self links are ignored for entry.link");
    assert_eq!(second.content, None, "src-only content is ignored");
    assert_eq!(second.summary, None);
    assert_eq!(second.id, None);
    assert_eq!(second.published, None);
    assert_eq!(second.updated, None, "a date without an offset is invalid");
    assert!(second.authors.is_empty());
    assert!(second.categories.is_empty());
    assert!(second.enclosures.is_empty());
}

#[test]
fn atom_empty_feed_and_minimal_document() {
    let feed = parse("<feed/>").unwrap();
    assert_eq!(feed.feed_type, FeedType::Atom10);
    assert_eq!(feed.title, None);
    assert_eq!(feed.link, None);
    assert_eq!(feed.description, None);
    assert_eq!(feed.language, None);
    assert_eq!(feed.updated, None);
    assert_eq!(feed.published, None);
    assert!(feed.authors.is_empty());
    assert!(feed.categories.is_empty());
    assert!(feed.entries.is_empty());

    let feed =
        parse(r#"<feed xmlns="http://www.w3.org/2005/Atom"><title>Only title</title></feed>"#)
            .unwrap();
    assert_eq!(feed.title.as_deref(), Some("Only title"));
    assert!(feed.entries.is_empty());
}

#[test]
fn atom_link_preference_and_fallbacks() {
    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom">
          <link rel="self" href="https://example.com/feed.xml"/>
          <link rel="alternate" href="https://example.com/home"/>
          <link rel="alternate" href="https://example.com/second"/>
        </feed>"#,
    )
    .unwrap();
    assert_eq!(feed.link.as_deref(), Some("https://example.com/home"));

    // A link with no rel is an alternate link.
    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom">
          <link rel="self" href="https://example.com/feed.xml"/>
          <link href="https://example.com/default"/>
        </feed>"#,
    )
    .unwrap();
    assert_eq!(feed.link.as_deref(), Some("https://example.com/default"));

    // rel values are case-insensitive and can be space-separated tokens.
    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom">
          <link rel="SELF" href="https://example.com/feed.xml"/>
          <link rel="alternate something" href="https://example.com/alt"/>
        </feed>"#,
    )
    .unwrap();
    assert_eq!(feed.link.as_deref(), Some("https://example.com/alt"));

    // self and enclosure links are never used as the primary link.
    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom">
          <link rel="self" href="https://example.com/feed.xml"/>
          <link rel="enclosure" href="https://example.com/a.mp3"/>
        </feed>"#,
    )
    .unwrap();
    assert_eq!(feed.link, None);

    // Fallback: first link that is neither self nor enclosure.
    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom">
          <link rel="self" href="https://example.com/feed.xml"/>
          <link rel="enclosure" href="https://example.com/a.mp3"/>
          <link rel="hub" href="https://hub.example.com/"/>
          <link rel="related" href="https://example.com/related"/>
        </feed>"#,
    )
    .unwrap();
    assert_eq!(feed.link.as_deref(), Some("https://hub.example.com/"));

    // Entries use the same preference rules.
    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom"><entry>
          <link rel="self" href="https://example.com/e"/>
          <link rel="alternate" href="https://example.com/e.html"/>
        </entry></feed>"#,
    )
    .unwrap();
    assert_eq!(
        feed.entries[0].link.as_deref(),
        Some("https://example.com/e.html")
    );

    // Links without href are skipped.
    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom">
          <link rel="alternate"/>
          <link rel="alternate" href="  "/>
          <link rel="alternate" href="https://example.com/real"/>
        </feed>"#,
    )
    .unwrap();
    assert_eq!(feed.link.as_deref(), Some("https://example.com/real"));
}

#[test]
fn atom_subtitle_preferred_over_tagline() {
    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom"><tagline>Old style</tagline><subtitle>New style</subtitle></feed>"#,
    )
    .unwrap();
    assert_eq!(feed.description.as_deref(), Some("New style"));

    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom"><tagline>Only tagline</tagline></feed>"#,
    )
    .unwrap();
    assert_eq!(feed.description.as_deref(), Some("Only tagline"));

    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom"><subtitle>Sub</subtitle><tagline>Tag</tagline></feed>"#,
    )
    .unwrap();
    assert_eq!(feed.description.as_deref(), Some("Sub"));
}

#[test]
fn atom_published_is_not_derived_from_updated() {
    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom">
          <updated>2026-01-02T03:04:05Z</updated>
          <entry>
            <title>Entry</title>
            <updated>2026-01-02T03:04:05Z</updated>
          </entry>
        </feed>"#,
    )
    .unwrap();
    assert_eq!(
        feed.updated.unwrap().to_rfc3339(),
        "2026-01-02T03:04:05+00:00"
    );
    assert_eq!(feed.published, None);
    assert_eq!(feed.entries[0].published, None);
    assert_eq!(
        feed.entries[0].updated.unwrap().to_rfc3339(),
        "2026-01-02T03:04:05+00:00"
    );

    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom">
          <entry>
            <published>2026-01-01T00:00:00Z</published>
            <updated>2026-01-02T00:00:00Z</updated>
          </entry>
        </feed>"#,
    )
    .unwrap();
    assert_eq!(
        feed.entries[0].published.unwrap().to_rfc3339(),
        "2026-01-01T00:00:00+00:00"
    );
    assert_eq!(
        feed.entries[0].updated.unwrap().to_rfc3339(),
        "2026-01-02T00:00:00+00:00"
    );
}

#[test]
fn atom_authors_categories_and_content_rules() {
    let feed = parse(
        r#"<feed xmlns="http://www.w3.org/2005/Atom">
          <author><name>  Ada  </name><email>ada@example.com</email><uri>https://example.com</uri></author>
          <author>  Grace  </author>
          <author><email>noname@example.com</email></author>
          <category term="a"/>
          <category/>
          <category term="b"/>
          <entry>
            <content type="xhtml"><div xmlns="http://www.w3.org/1999/xhtml"><p>Hello <b>XHTML</b></p></div></content>
            <summary>Plain summary</summary>
          </entry>
          <entry>
            <content src="https://example.com/video.mp4"/>
            <summary>Only src, no content</summary>
          </entry>
        </feed>"#,
    )
    .unwrap();
    assert_eq!(feed.authors, vec!["Ada", "Grace", "noname@example.com"]);
    assert_eq!(feed.categories, vec!["a", "b"]);
    // Markup inside child elements is flattened to text.
    assert_eq!(feed.entries[0].content.as_deref(), Some("Hello XHTML"));
    assert_eq!(feed.entries[0].summary.as_deref(), Some("Plain summary"));
    assert_eq!(feed.entries[1].content, None);
    assert_eq!(
        feed.entries[1].summary.as_deref(),
        Some("Only src, no content")
    );
}

#[test]
fn atom_namespace_prefixes_are_stripped() {
    let xml = r#"<atom:feed xmlns:atom="http://www.w3.org/2005/Atom" xml:lang="fr">
      <atom:title>Prefixed</atom:title>
      <atom:link rel="alternate" href="https://example.com/prefixed"/>
      <atom:category term="prefixed"/>
      <atom:entry>
        <atom:title>Entry title</atom:title>
        <atom:id>urn:uuid:1</atom:id>
        <atom:updated>2026-12-15T09:30:00Z</atom:updated>
        <atom:author><atom:name>Prefix Author</atom:name></atom:author>
        <atom:link rel="alternate" href="https://example.com/prefixed/1"/>
        <atom:link rel="enclosure" href="https://example.com/f.ogg" type="audio/ogg" length="7"/>
        <atom:category term="nested"/>
      </atom:entry>
    </atom:feed>"#;
    let feed = parse(xml).unwrap();
    assert_eq!(feed.feed_type, FeedType::Atom10);
    assert_eq!(feed.title.as_deref(), Some("Prefixed"));
    assert_eq!(feed.link.as_deref(), Some("https://example.com/prefixed"));
    assert_eq!(feed.language.as_deref(), Some("fr"));
    assert_eq!(feed.categories, vec!["prefixed"]);
    let entry = &feed.entries[0];
    assert_eq!(entry.title.as_deref(), Some("Entry title"));
    assert_eq!(entry.id.as_deref(), Some("urn:uuid:1"));
    assert_eq!(entry.authors, vec!["Prefix Author"]);
    assert_eq!(
        entry.link.as_deref(),
        Some("https://example.com/prefixed/1")
    );
    assert_eq!(
        entry.enclosures,
        vec![Enclosure {
            url: "https://example.com/f.ogg".to_owned(),
            mime_type: Some("audio/ogg".to_owned()),
            length: Some(7),
        }]
    );
    assert_eq!(entry.categories, vec!["nested"]);
}

#[test]
fn attributes_accept_single_double_and_odd_whitespace() {
    let xml = "<rss version='2.0'><channel><item>\n<enclosure\n  url = 'https://example.com/x?q=1&amp;r=2'\n  type = \"audio/mpeg\"\n  length = '42'\n></enclosure>\n</item></channel></rss>";
    let feed = parse(xml).unwrap();
    assert_eq!(
        feed.entries[0].enclosures,
        vec![Enclosure {
            url: "https://example.com/x?q=1&r=2".to_owned(),
            mime_type: Some("audio/mpeg".to_owned()),
            length: Some(42),
        }]
    );
}

#[test]
fn rfc2822_dates() {
    assert_eq!(
        rss_item_pub_date("Tue, 10 Jun 2003 04:00:00 GMT").as_deref(),
        Some("2003-06-10T04:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("Tue, 10 Jun 2003 04:00:00 UT").as_deref(),
        Some("2003-06-10T04:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("10 Jun 2003 04:00:00 EST").as_deref(),
        Some("2003-06-10T09:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("10 Jun 2003 04:00:00 EDT").as_deref(),
        Some("2003-06-10T08:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("10 Jun 2003 04:00:00 CST").as_deref(),
        Some("2003-06-10T10:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("10 Jun 2003 04:00:00 CDT").as_deref(),
        Some("2003-06-10T09:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("10 Jun 2003 04:00:00 MST").as_deref(),
        Some("2003-06-10T11:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("10 Jun 2003 04:00:00 MDT").as_deref(),
        Some("2003-06-10T10:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("10 Jun 2003 04:00:00 PST").as_deref(),
        Some("2003-06-10T12:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("10 Jun 2003 04:00:00 PDT").as_deref(),
        Some("2003-06-10T11:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("Wed, 15 Dec 2026 09:30:00 +0200").as_deref(),
        Some("2026-12-15T07:30:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("Wed, 15 Dec 2026 09:30:00 -0530").as_deref(),
        Some("2026-12-15T15:00:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("15 Dec 2026 09:30 PDT").as_deref(),
        Some("2026-12-15T16:30:00+00:00")
    );
    // Two-digit years follow RFC 2822: 00-49 -> 2000s, 50-99 -> 1900s.
    assert_eq!(
        rss_item_pub_date("15 Dec 26 09:30:00 GMT").as_deref(),
        Some("2026-12-15T09:30:00+00:00")
    );
    assert_eq!(
        rss_item_pub_date("15 Dec 99 09:30:00 GMT").as_deref(),
        Some("1999-12-15T09:30:00+00:00")
    );
    // Full month names and lowercase zone names.
    assert_eq!(
        rss_item_pub_date("15 December 2026 09:30:00 gmt").as_deref(),
        Some("2026-12-15T09:30:00+00:00")
    );
    // Leap day.
    assert_eq!(
        rss_item_pub_date("Thu, 29 Feb 2024 00:00:00 +0000").as_deref(),
        Some("2024-02-29T00:00:00+00:00")
    );
}

#[test]
fn invalid_rfc2822_dates_become_none() {
    for bad in [
        "",
        "not a date",
        "Wed, 15 Dec 2026 09:30:00",
        "Wed, 15 Dec 2026 09:30:00 XYZ",
        "Wed, 15 Dec 2026 09:30:00 +2500",
        "Wed, 15 Dec 2026 09:30:00 +0260",
        "Wed, 15 Dec 2026 25:30:00 GMT",
        "Wed, 15 Dec 2026 09:61:00 GMT",
        "Wed, 15 Dec 2026 09:30:61 GMT",
        "31 Feb 2026 09:30:00 GMT",
        "29 Feb 2023 09:30:00 GMT",
        "Wed, 32 Dec 2026 09:30:00 GMT",
        "Wed, 15 Foo 2026 09:30:00 GMT",
        "Wed, 15 Dec 12026 09:30:00 GMT",
        "Wed, 15 Dec 2026 09:30:00 GMT (comment)",
        "Wed, 15 Dec 2026 9:30:00 GMT extra",
        "Wed, 15/12/2026 09:30:00 GMT",
    ] {
        assert_eq!(rss_item_pub_date(bad), None, "date {bad:?} should fail");
    }
}

#[test]
fn rfc3339_dates() {
    assert_eq!(
        atom_updated("2026-12-15T09:30:00Z").as_deref(),
        Some("2026-12-15T09:30:00+00:00")
    );
    assert_eq!(
        atom_updated("2026-12-15T09:30:00.5Z").as_deref(),
        Some("2026-12-15T09:30:00.500+00:00")
    );
    assert_eq!(
        atom_updated("2026-12-15T09:30:00.123456+02:00").as_deref(),
        Some("2026-12-15T07:30:00.123456+00:00")
    );
    assert_eq!(
        atom_updated("2026-12-15T09:30:00-05:00").as_deref(),
        Some("2026-12-15T14:30:00+00:00")
    );
    assert_eq!(
        atom_updated("2026-12-15t09:30:00z").as_deref(),
        Some("2026-12-15T09:30:00+00:00")
    );

    for bad in [
        "",
        "2026-12-15T09:30:00",
        "2026-12-15 09:30:00",
        "2026-13-01T00:00:00Z",
        "2026-12-32T00:00:00Z",
        "2026-12-15T24:00:00Z",
        "2026-12-15",
        "2026-12-15T09:30:00+0200",
        "Tue, 15 Dec 2026 09:30:00 GMT",
    ] {
        assert_eq!(atom_updated(bad), None, "date {bad:?} should fail");
    }
}

#[test]
fn malformed_xml_is_reported() {
    let cases: &[&str] = &[
        "",
        "   \n\t ",
        "hello",
        "<rss><channel></channel>",
        "<rss><channel></rss>",
        "<rss><channel></channel></rss><rss/>",
        "<rss><channel></channel></rss> trailing",
        "text before <rss><channel></channel></rss>",
        "<rss><channel></channel></rss></extra>",
        "<!-- unclosed comment",
        "<?xml version=\"1.0\"",
        "<rss><channel><title>x</title></channel></rss",
        "<rss version=\"2.0><channel/></rss>",
        "<rss version=2.0><channel/></rss>",
        "<rss version></rss>",
        "<rss version=\"2.0\" version=\"2\"><channel/></rss>",
        "<rss version=\"2.0\"><channel><title>x<</title></channel></rss>",
        "<![CDATA[outside]]><rss><channel/></rss>",
        "<rss version=\"2.0\"><channel><title><![CDATA[unterminated</title></channel></rss>",
        "<rss version=\"2.0\"><channel><title>x</title></channel></rss><!-- unclosed",
        "<rss version=\"2.0\"><channel><title>&#xZZ;</title></channel></rss>",
        "<rss version=\"2.0\"><channel><title><![CDATA[x]]></title><![CDATA[</channel></rss>",
        "<rss version=\"2.0\"><channel><title a=\"<\">x</title></channel></rss>",
        "<rss version=\"2.0\"><channel><title>x</title></channel></rss><!ENTITY foo \"bar\">",
        "<rss version=\"2.0\"><channel><title>x</title></channel>",
        "<rss version=\"2.0\"><channel><title>x</titl></channel></rss>",
    ];
    for case in cases {
        let result = parse(case);
        assert!(
            matches!(result, Err(FeedError::MalformedXml(_))),
            "input {case:?} gave {result:?}"
        );
    }
}

#[test]
fn doctype_is_skipped_and_entities_are_not_expanded() {
    let xml = r#"<?xml version="1.0"?>
<!DOCTYPE rss [
  <!ENTITY custom "expanded text">
  <!ELEMENT rss ANY>
]>
<rss version="2.0"><channel><title>A &custom; title</title></channel></rss>"#;
    let feed = parse(xml).unwrap();
    assert_eq!(feed.title.as_deref(), Some("A &custom; title"));
}

#[test]
fn non_feed_documents_are_not_a_feed() {
    for xml in [
        "<html><body>Hello</body></html>",
        "<root><title>Not a feed</title></root>",
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
        "<?xml version=\"1.0\"?><document/>",
        "<rss version=\"2.0\"></rss>",
        "<rss version=\"2.0\"><notchannel/></rss>",
        "<FEED><title>Wrong case</title></FEED>",
        "<feedish/>",
    ] {
        let result = parse(xml);
        assert!(
            matches!(result, Err(FeedError::NotAFeed)),
            "input {xml:?} gave {result:?}"
        );
    }
}

#[test]
fn rdf_root_is_unsupported() {
    let xml = r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns="http://purl.org/rss/1.0/"><channel><title>RSS 1.0</title></channel></rdf:RDF>"#;
    match parse(xml) {
        Err(FeedError::Unsupported(message)) => assert!(message.contains("RDF")),
        other => panic!("unexpected result: {other:?}"),
    }
}

#[test]
fn error_display_and_trait() {
    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<FeedError>();
    assert_eq!(
        FeedError::MalformedXml("bad".to_owned()).to_string(),
        "malformed XML: bad"
    );
    assert_eq!(
        FeedError::NotAFeed.to_string(),
        "document is not an RSS or Atom feed"
    );
    assert_eq!(
        FeedError::Unsupported("RDF".to_owned()).to_string(),
        "unsupported feed format: RDF"
    );
}

#[test]
fn utf8_bom_and_non_ascii_content() {
    let xml = "\u{feff}<rss version=\"2.0\"><channel><title>Über Café — 日本語</title><item><dc:creator>José</dc:creator><title>emoji 😀</title></item></channel></rss>";
    let feed = parse(xml).unwrap();
    assert_eq!(feed.title.as_deref(), Some("Über Café — 日本語"));
    assert_eq!(feed.entries[0].title.as_deref(), Some("emoji 😀"));
    assert_eq!(feed.entries[0].authors, vec!["José"]);
}

#[test]
fn rss_order_of_fields_is_preserved_for_lists() {
    let xml = r#"<rss version="2.0"><channel>
      <category>first</category>
      <category> second </category>
      <category>third</category>
      <item>
        <dc:creator>One</dc:creator>
        <category>c1</category>
        <author>Two</author>
        <dc:creator>Three</dc:creator>
        <category>c2</category>
        <enclosure url="https://example.com/1" length="1"/>
        <enclosure url="https://example.com/2" length="2"/>
      </item>
    </channel></rss>"#;
    let feed = parse(xml).unwrap();
    assert_eq!(feed.categories, vec!["first", "second", "third"]);
    let item = &feed.entries[0];
    assert_eq!(item.authors, vec!["One", "Two", "Three"]);
    assert_eq!(item.categories, vec!["c1", "c2"]);
    assert_eq!(
        item.enclosures
            .iter()
            .map(|e| e.url.as_str())
            .collect::<Vec<_>>(),
        vec!["https://example.com/1", "https://example.com/2"]
    );
}

#[test]
fn rss_item_pub_date_sets_both_dates_and_first_valid_date_wins() {
    let xml = r#"<rss version="2.0"><channel><item>
      <pubDate>nonsense</pubDate>
      <pubDate>Wed, 15 Dec 2026 09:30:00 +0000</pubDate>
      <pubDate>Thu, 16 Dec 2026 09:30:00 +0000</pubDate>
    </item></channel></rss>"#;
    let feed = parse(xml).unwrap();
    let item = &feed.entries[0];
    assert_eq!(
        item.published.unwrap().to_rfc3339(),
        "2026-12-15T09:30:00+00:00"
    );
    assert_eq!(item.updated, item.published);

    // Channel dates are independent: invalid lastBuildDate stays None.
    let xml = r#"<rss version="2.0"><channel>
      <pubDate>Wed, 15 Dec 2026 09:30:00 GMT</pubDate>
      <lastBuildDate>yesterday</lastBuildDate>
    </channel></rss>"#;
    let feed = parse(xml).unwrap();
    assert!(feed.published.is_some());
    assert_eq!(feed.updated, None);
    assert_eq!(feed.published, None.or(feed.published));
}

#[test]
fn rfc2822_years_must_be_unsigned_digits() {
    for bad in [
        "15 Dec +026 09:30:00 GMT",
        "15 Dec -001 09:30:00 GMT",
        "15 Dec +26 09:30:00 GMT",
    ] {
        assert_eq!(rss_item_pub_date(bad), None, "date {bad:?} should fail");
    }
    assert_eq!(
        rss_item_pub_date("15 Dec 2026 09:30:00 GMT").as_deref(),
        Some("2026-12-15T09:30:00+00:00")
    );
}
