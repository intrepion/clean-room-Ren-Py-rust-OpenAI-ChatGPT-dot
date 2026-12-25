import copy
import importlib.util
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).with_name("mac-evidence.py")
spec = importlib.util.spec_from_file_location("mac_evidence", SCRIPT)
evidence = importlib.util.module_from_spec(spec)
spec.loader.exec_module(evidence)
REPO = "owner/storyloom"
MAIN, HEAD, TREE = "a" * 40, "b" * 40, "c" * 40


class EvidenceTests(unittest.TestCase):
    def setUp(self):
        self.pr = {"number": 7, "merged_at": "date", "merge_commit_sha": MAIN,
                   "base": {"ref": "main"}, "head": {"sha": HEAD, "repo": {"full_name": REPO}}}
        self.run = {"id": 11, "head_sha": HEAD, "event": "pull_request",
                    "path": evidence.WORKFLOW, "status": "completed", "conclusion": "success",
                    "head_repository": {"full_name": REPO}}
        self.job = {"name": evidence.MAC_JOB, "status": "completed", "conclusion": "success",
                    "steps": [{"name": "Verify exact PR-head checkout", "status": "completed",
                               "conclusion": "success"}]}
        self.head_tree = TREE

    def api(self, path):
        if path == f"git/commits/{MAIN}":
            return {"tree": {"sha": TREE}}
        if path == f"git/commits/{HEAD}":
            return {"tree": {"sha": self.head_tree}}
        if path == f"commits/{MAIN}/pulls":
            return [self.pr]
        if path.startswith("actions/workflows/ci.yml/runs?"):
            return {"workflow_runs": [self.run]}
        if path == "actions/runs/11/jobs?filter=latest&per_page=100":
            return {"jobs": [self.job]}
        self.fail(f"unexpected API request: {path}")

    def verify(self):
        return evidence.verified(self.api, REPO, MAIN)

    def test_exact_tree(self):
        self.assertEqual(self.verify(), {"pr": 7, "head": HEAD, "tree": TREE, "run": 11})

    def test_changed_tree(self):
        self.head_tree = "d" * 40
        self.assertIsNone(self.verify())

    def test_wrong_pr(self):
        for k, v in (("merged_at", None), ("merge_commit_sha", HEAD), ("base", {"ref": "other"}),
                     ("head", {"sha": HEAD, "repo": {"full_name": "fork/storyloom"}})):
            original = copy.deepcopy(self.pr)
            self.pr[k] = v
            self.assertIsNone(self.verify(), k)
            self.pr = original

    def test_wrong_run(self):
        for k, v in (("head_sha", MAIN), ("event", "push"), ("path", "other.yml"),
                     ("status", "in_progress"), ("conclusion", "cancelled"),
                     ("head_repository", {"full_name": "fork/storyloom"})):
            original = self.run.copy()
            self.run[k] = v
            self.assertIsNone(self.verify(), k)
            self.run = original

    def test_wrong_job(self):
        for k, v in (("name", "Other Mac job"), ("status", "queued"), ("conclusion", "cancelled"),
                     ("steps", []), ("steps", [{"name": "Verify exact PR-head checkout",
                                                "status": "completed", "conclusion": "skipped"}])):
            original = self.job.copy()
            self.job[k] = v
            self.assertIsNone(self.verify(), k)
            self.job = original

    def test_non_push_and_missing_credentials_fallback(self):
        for event, ref in (("pull_request", "refs/pull/7/merge"),
                           ("workflow_dispatch", "refs/heads/main"),
                           ("push", "refs/heads/other"), ("push", "refs/heads/main")):
            with tempfile.TemporaryDirectory() as directory:
                output = Path(directory) / "out"
                env = {**os.environ, "GITHUB_EVENT_NAME": event, "GITHUB_REF": ref,
                       "GITHUB_OUTPUT": str(output)}
                env.pop("GH_TOKEN", None)
                subprocess.run([sys.executable, SCRIPT], env=env, check=True, capture_output=True)
                self.assertIn("macos-latest", output.read_text())


if __name__ == "__main__":
    unittest.main()
