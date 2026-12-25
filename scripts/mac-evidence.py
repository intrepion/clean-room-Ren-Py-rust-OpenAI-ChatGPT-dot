"""Reuse a successful same-repository PR Mac check only for an identical tree."""
import json
import os
import re
from pathlib import Path
from urllib.parse import urlencode
from urllib.request import Request, urlopen

MAC_JOB = "Rust · macos-latest"
WORKFLOW = ".github/workflows/ci.yml"
ALL = ["ubuntu-latest", "windows-latest", "macos-latest"]
SHA = re.compile(r"[0-9a-f]{40}")


def sha(value):
    if not isinstance(value, str) or not SHA.fullmatch(value):
        raise ValueError("invalid commit/tree SHA")
    return value


def verified(api, repo, commit):
    """Return evidence metadata or None; never treat a missing API field as proof."""
    commit = sha(commit)
    tree = sha(api(f"git/commits/{commit}")["tree"]["sha"])
    prs = api(f"commits/{commit}/pulls")
    for pr in prs:
        head = pr.get("head") or {}
        if not (pr.get("merged_at") and pr.get("merge_commit_sha") == commit
                and (pr.get("base") or {}).get("ref") == "main"
                and (head.get("repo") or {}).get("full_name") == repo):
            continue
        head_sha = sha(head["sha"])
        if sha(api(f"git/commits/{head_sha}")["tree"]["sha"]) != tree:
            continue
        # Use only this tracked workflow, not similarly-named arbitrary jobs.
        runs = api("actions/workflows/ci.yml/runs?" + urlencode({
            "head_sha": head_sha, "event": "pull_request", "status": "success",
            "per_page": 100,
        }))["workflow_runs"]
        for run in runs:
            if not (run.get("head_sha") == head_sha
                    and run.get("event") == "pull_request"
                    and run.get("path") == WORKFLOW
                    and run.get("status") == "completed"
                    and run.get("conclusion") == "success"
                    and (run.get("head_repository") or {}).get("full_name") == repo):
                continue
            run_id = int(run["id"])
            jobs = api(f"actions/runs/{run_id}/jobs?filter=latest&per_page=100")["jobs"]
            mac = [job for job in jobs if job.get("name") == MAC_JOB]
            if len(mac) == 1 and mac[0].get("status") == "completed" and mac[0].get("conclusion") == "success":
                # This named step was introduced with explicit PR-head checkout.
                # Old runs without the step are never eligible for reuse.
                steps = mac[0].get("steps") or []
                if any(step.get("name") == "Verify exact PR-head checkout"
                       and step.get("status") == "completed"
                       and step.get("conclusion") == "success" for step in steps):
                    return {"pr": pr["number"], "head": head_sha, "tree": tree, "run": run_id}
    return None


def main():
    evidence = None
    if os.environ.get("GITHUB_EVENT_NAME") == "push" and os.environ.get("GITHUB_REF") == "refs/heads/main":
        try:
            repo = os.environ["GITHUB_REPOSITORY"]
            token = os.environ["GH_TOKEN"]

            def api(path):
                request = Request(
                    f"https://api.github.com/repos/{repo}/{path}",
                    headers={"Authorization": f"Bearer {token}", "Accept": "application/vnd.github+json",
                             "X-GitHub-Api-Version": "2022-11-28"},
                )
                with urlopen(request, timeout=15) as response:
                    return json.load(response)

            evidence = verified(api, repo, os.environ["GITHUB_SHA"])
        except (OSError, ValueError, KeyError, TypeError) as error:
            print(f"Mac evidence unavailable ({type(error).__name__}); running full Mac verification.")
    matrix = ALL[:-1] if evidence else ALL
    print(f"Verified Mac evidence: {json.dumps(evidence)}" if evidence else "Running full Mac verification.")
    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        print("os=" + json.dumps(matrix), file=output)


if __name__ == "__main__":
    main()
