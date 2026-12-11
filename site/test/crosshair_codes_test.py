"""The crosshair gallery on /deadlock-crosshair-codes draws what the config builder draws and copies
what it copies. Run with plain Python and Node:  python3 site/test/crosshair_codes_test.py

- every crosshair's layout (at 1080p, 1440p and 4K) and console line equal configs-crosshair.js,
- the page has one card per crosshair, each with a preview, its console line and its code,
- names from the data are escaped in the HTML.
"""
import html
import json
import subprocess
import sys
import unittest
from pathlib import Path

SITE = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(SITE))
sys.dont_write_bytecode = True
import crosshair_codes as X  # noqa: E402

NODE = """
const fs = require("fs"), path = require("path"), vm = require("vm");
const sandbox = { module: { exports: {} }, console };
vm.runInNewContext(fs.readFileSync(path.join(process.argv[1], "configs-crosshair.js"), "utf8"), sandbox);
const X = sandbox.module.exports;
const input = JSON.parse(fs.readFileSync(0, "utf8"));
const out = {};
for (const id of Object.keys(input)) {
  const c = X.clamp(X.normalize(input[id]));
  out[id] = { line: X.consoleLine(c), layouts: [1, 1.3333333, 2].map((s) => X.layout(c, s)) };
}
process.stdout.write(JSON.stringify(out));
"""


class Gallery(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = X.load()
        raw = {r["id"]: r["config"] for r in json.loads((X.DATA / "crosshairs.json").read_text())["crosshairs"]}
        res = subprocess.run(["node", "-e", NODE, str(SITE)], input=json.dumps(raw), capture_output=True,
                             text=True, check=True)
        cls.js = json.loads(res.stdout)

    def test_layout_and_line_match_the_builder(self):
        self.assertGreaterEqual(len(self.rows), 12)
        for cid, _, c, _ in self.rows:
            for scale, want in zip([1, 1.3333333, 2], self.js[cid]["layouts"]):
                self.assertEqual(X.layout(c, scale), want, f"{cid} at scale {scale}")
            self.assertEqual(X.console_line(c), self.js[cid]["line"], cid)

    def test_preview_fits(self):
        for cid, _, c, _ in self.rows:
            self.assertLessEqual(X.layout(c, 1)["reach"], X.VIEW / 2, cid)

    def test_cards(self):
        page = X.gallery_html(lambda s: html.escape(s, quote=True))
        self.assertEqual(page.count('<li class="xh"'), len(self.rows))
        self.assertEqual(page.count("<svg "), len(self.rows))
        for cid, name, c, code in self.rows:
            self.assertIn(html.escape(name), page)
            self.assertIn(html.escape(X.console_line(c)), page)
            if code:
                self.assertIn(code, page)

    def test_names_are_escaped(self):
        rows = [("x", '<script>alert(1)</script> "q"', X.normalize({}), "")]
        old = X.load
        X.load = lambda: rows
        try:
            page = X.gallery_html(lambda s: html.escape(s, quote=True))
        finally:
            X.load = old
        self.assertNotIn("<script>", page)
        self.assertIn("&lt;script&gt;", page)


if __name__ == "__main__":
    unittest.main()
