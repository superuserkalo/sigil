"""IndexNow: which changed files become URLs, and that noindex pages and other hosts stay out."""

import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import indexnow  # noqa: E402

PATCH = """diff --git a/site/data/patches/2026-12-10-6909.json b/site/data/patches/2026-12-10-6909.json
diff --git a/site/patches/2026-12-10-6909.html b/site/patches/2026-12-10-6909.html
diff --git a/site/patches/2026-12-10-6909.md b/site/patches/2026-12-10-6909.md
diff --git a/site/patches/2026-12-01-6894.html b/site/patches/2026-12-01-6894.html
diff --git a/site/patches/hero/abrams.html b/site/patches/hero/abrams.html
diff --git a/site/patches.html b/site/patches.html
diff --git a/site/sitemap.xml b/site/sitemap.xml
diff --git a/site/patches/feed.xml b/site/patches/feed.xml
"""


class IndexNowTest(unittest.TestCase):
    def test_pages_become_urls_on_the_site_only(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / "site/patches/hero").mkdir(parents=True)
            (root / "site/patches/2026-12-10-6909.html").write_text('<meta name="robots" content="noindex,follow">')
            (root / "site/patches/2026-12-01-6894.html").write_text('<meta name="robots" content="max-image-preview:large">')
            (root / "site/patches/hero/abrams.html").write_text("<title>Abrams</title>")
            got = indexnow.urls(PATCH, root)
        self.assertEqual(got, [
            "https://sigilmods.app/patches",
            "https://sigilmods.app/patches/2026-12-01-6894",
            "https://sigilmods.app/patches/hero/abrams",
        ])

    def test_a_removed_page_is_still_sent(self):
        with tempfile.TemporaryDirectory() as d:
            got = indexnow.urls("diff --git a/site/patches/2026-01-01-6000.html b/site/patches/2026-01-01-6000.html\n", Path(d))
        self.assertEqual(got, ["https://sigilmods.app/patches/2026-01-01-6000"])

    def test_the_undocumented_page_is_a_page(self):
        self.assertEqual(indexnow.url_for("site/patches/undocumented.html"), "https://sigilmods.app/patches/undocumented")

    def test_other_paths_are_not_pages(self):
        for p in ("site/index.html", "site/patches/../index.html", "site/patches/feed.xml",
                  "site/patches/hero/../../x.html", "site/data/patches/index.json"):
            self.assertIsNone(indexnow.url_for(p), p)

    def test_key_file_is_found(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "llms.txt").write_text("x")
            (Path(d) / ("a" * 32 + ".txt")).write_text("a" * 32)
            self.assertEqual(indexnow.find_key(Path(d)), "a" * 32)

    def test_the_committed_key_file_matches(self):
        self.assertIsNotNone(indexnow.find_key())


if __name__ == "__main__":
    unittest.main()
