"""License notices: verbatim upstream texts and their embedding in the Playground (#38)."""
import hashlib
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest

from build_playground import NOTICES_PLACEHOLDER, inject_notices, notices_html

ROOT = pathlib.Path(__file__).resolve().parents[1]
# Upstream git blob ids of the license files reproduced in THIRD_PARTY_NOTICES.md.
UPSTREAM_BLOBS = {
    "96c240a21fc4d10afe7212d1ee7dd121d5dae78e",  # lojban/ilmentufa LICENSE
    "d6a82290738a9f78946cbcb4594535d6984086dd",  # tailwindlabs/tailwindcss v3.4.17 LICENSE
}

# grammar/camxes.peg, the unmodified upstream grammar of the camxes mode (#96).
CAMXES_PEG_BLOB = "be2c971af4b2a2455b2a7ca4825f2ccb08501f58"


PROJECT_HEADER = "MIT License\n\nCopyright (c) 2026 the lojban_peg_rs contributors\n\n"
MIT_START, MIT_END = "Permission is hereby granted", "SOFTWARE.\n"


def mit_body(text):
    """The MIT permission notice and disclaimer, from "Permission" to "SOFTWARE."."""
    start = text.index(MIT_START)
    return text[start:text.index(MIT_END, start) + len(MIT_END)]


def license_problems(license_text, reference_body):
    """Why LICENSE is not the project's MIT license, or [] if it is."""
    expected = PROJECT_HEADER + reference_body
    if not license_text.startswith(expected):
        return ["LICENSE does not start with the project copyright and the full MIT text"]
    return []


def git_blob(data):
    if isinstance(data, str):
        data = data.encode("utf-8")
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

    def test_camxes_grammar_is_the_unmodified_upstream_file(self):
        data = (ROOT / "grammar/camxes.peg").read_bytes()
        self.assertEqual(git_blob(data), CAMXES_PEG_BLOB)
        self.assertIn(CAMXES_PEG_BLOB, self.notices)
        # Negative control: line-ending conversion alone changes the blob id.
        self.assertNotEqual(git_blob(data.replace(b"\n", b"\r\n")), CAMXES_PEG_BLOB)

    def test_tailwind_version_matches_the_embedded_css(self):
        css = (ROOT / "web/playground.css").read_text(encoding="utf-8")
        versions = set(re.findall(r"tailwindcss v(\d+\.\d+\.\d+)", css))
        self.assertEqual(versions, {"3.4.17"})
        self.assertIn("tag `v3.4.17`", self.notices)

    def reference_mit_body(self):
        # Taken from the upstream LICENSE blocks whose blob ids are pinned
        # above, so the expected text is not a hand-copied constant.
        blocks = re.findall(r"```text\n(.*?)```", self.notices, re.S)
        bodies = {mit_body(b) for b in blocks}
        self.assertEqual(len(bodies), 1, "upstream MIT texts differ")
        return bodies.pop()

    def test_license_is_the_full_mit_text(self):
        license_text = (ROOT / "LICENSE").read_text(encoding="utf-8")
        body = self.reference_mit_body()
        self.assertEqual(license_problems(license_text, body), [])
        self.assertIn("THIRD_PARTY_NOTICES.md", license_text)
        # Negative controls: removing or editing the MIT text must be reported.
        self.assertTrue(license_problems(license_text.replace(body, ""), body))
        self.assertTrue(license_problems(
            license_text.replace("WITHOUT WARRANTY", "WITH WARRANTY", 1), body))
        self.assertTrue(license_problems(
            license_text.replace("lojban_peg_rs contributors", "someone", 1), body))

    def build(self, template):
        """Run the real build_playground.py CLI on a minimal Wasm fixture."""
        with tempfile.TemporaryDirectory() as temp:
            temp = pathlib.Path(temp)
            wasm, tpl, out = temp / "fixture.wasm", temp / "playground.html", temp / "out.html"
            wasm.write_bytes(b"\0asm\x01\0\0\0")
            tpl.write_text(template, encoding="utf-8")
            run = subprocess.run(
                [sys.executable, str(ROOT / "scripts/build_playground.py"),
                 "--wasm", str(wasm), "--template", str(tpl), "--out", str(out)],
                capture_output=True, text=True)
            return run.returncode, (out.read_text(encoding="utf-8") if out.exists() else "")

    def page_problems(self, page):
        problems = []
        if NOTICES_PLACEHOLDER in page:
            problems.append("placeholder left in the page")
        for name in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
            text = (ROOT / name).read_text(encoding="utf-8")
            escaped = text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
            if escaped not in page:
                problems.append(f"{name} is not embedded verbatim")
        return problems

    def test_built_playground_embeds_both_files_verbatim(self):
        template = (ROOT / "web/playground.html").read_text(encoding="utf-8")
        code, page = self.build(template)
        self.assertEqual(code, 0)
        self.assertEqual(self.page_problems(page), [])
        for marker in ("Masato Hagiwara", "lagleki, ilmen", "Tailwind Labs, Inc."):
            self.assertIn(marker, page)
        # Negative control: a page without the injected notices is reported.
        stripped = page
        for name in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
            stripped = re.sub(rf'<pre [^>]*data-notice="{re.escape(name)}">.*?</pre>',
                              "", stripped, flags=re.S)
        self.assertEqual(len(self.page_problems(stripped)), 2)
        self.assertTrue(self.page_problems(template))

    def test_missing_or_duplicated_placeholder_fails(self):
        template = (ROOT / "web/playground.html").read_text(encoding="utf-8")
        for broken in (template.replace(NOTICES_PLACEHOLDER, ""),
                       template.replace(NOTICES_PLACEHOLDER, NOTICES_PLACEHOLDER * 2)):
            with self.assertRaises(SystemExit):
                inject_notices(broken, notices_html())
            code, _ = self.build(broken)
            self.assertNotEqual(code, 0)


if __name__ == "__main__":
    unittest.main()
