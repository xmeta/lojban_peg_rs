"""License notices: verbatim upstream texts and their embedding in the Playground (#38)."""
import hashlib
import pathlib
import re
import unittest

from build_playground import NOTICES_PLACEHOLDER, inject_notices, notices_html

ROOT = pathlib.Path(__file__).resolve().parents[1]
# Upstream git blob ids of the license files reproduced in THIRD_PARTY_NOTICES.md.
UPSTREAM_BLOBS = {
    "96c240a21fc4d10afe7212d1ee7dd121d5dae78e",  # lojban/ilmentufa LICENSE
    "d6a82290738a9f78946cbcb4594535d6984086dd",  # tailwindlabs/tailwindcss v3.4.17 LICENSE
}


def git_blob(text):
    data = text.encode("utf-8")
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


class NoticeTests(unittest.TestCase):
    def setUp(self):
        self.notices = (ROOT / "THIRD_PARTY_NOTICES.md").read_text(encoding="utf-8")

    def test_upstream_licenses_are_verbatim(self):
        blocks = re.findall(r"```text\n(.*?)```", self.notices, re.S)
        self.assertEqual({git_blob(b) for b in blocks}, UPSTREAM_BLOBS)
        for blob in UPSTREAM_BLOBS:
            self.assertIn(blob, self.notices)
        # Negative control: a one-character edit changes the blob id.
        self.assertNotIn(git_blob(blocks[0].replace("MIT", "MlT", 1)), UPSTREAM_BLOBS)

    def test_tailwind_version_matches_the_embedded_css(self):
        css = (ROOT / "web/playground.css").read_text(encoding="utf-8")
        versions = set(re.findall(r"tailwindcss v(\d+\.\d+\.\d+)", css))
        self.assertEqual(versions, {"3.4.17"})
        self.assertIn("tag `v3.4.17`", self.notices)

    def test_license_states_the_project_copyright(self):
        license_text = (ROOT / "LICENSE").read_text(encoding="utf-8")
        self.assertIn("Copyright (c) 2026 the lojban_peg_rs contributors", license_text)
        self.assertIn("THIRD_PARTY_NOTICES.md", license_text)

    def test_playground_embeds_both_files_verbatim(self):
        template = (ROOT / "web/playground.html").read_text(encoding="utf-8")
        page = inject_notices(template, notices_html())
        self.assertNotIn(NOTICES_PLACEHOLDER, page)
        for name in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
            text = (ROOT / name).read_text(encoding="utf-8")
            escaped = text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
            self.assertIn(escaped, page)
        for marker in ("Masato Hagiwara", "lagleki, ilmen", "Tailwind Labs, Inc."):
            self.assertIn(marker, page)

    def test_missing_or_duplicated_placeholder_fails(self):
        template = (ROOT / "web/playground.html").read_text(encoding="utf-8")
        for broken in (template.replace(NOTICES_PLACEHOLDER, ""),
                       template.replace(NOTICES_PLACEHOLDER, NOTICES_PLACEHOLDER * 2)):
            with self.assertRaises(SystemExit):
                inject_notices(broken, notices_html())


if __name__ == "__main__":
    unittest.main()
