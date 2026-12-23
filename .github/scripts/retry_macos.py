"""Retry a current Tier 1 Mac job once if GitHub never assigned a runner."""

import json
import os
from pathlib import Path
import subprocess

UNASSIGNED = "The job was not acquired by Runner of type hosted even after multiple attempts"


def candidate(repo, run, get):
    """Fail closed on incomplete results, real failures and stale PR events."""
    if (
        run["path"] != ".github/workflows/tier1.yml"
        or run["run_attempt"] != 1
        or (run.get("head_repository") or {}).get("full_name") != repo
    ):
        return None

    result = get(f"actions/runs/{run['id']}/jobs")
    unsuccessful = [job for job in result["jobs"] if job["conclusion"] != "success"]
    if len(result["jobs"]) != result["total_count"] or len(unsuccessful) != 1:
        return None
    job = unsuccessful[0]
    if (
        job["name"] != "Verify (xcode-27)"
        or job["labels"] != ["xcode-27"]
        or job["run_attempt"] != 1
        or job["conclusion"] != "cancelled"
        or job["runner_id"] != 0
        or job["steps"] != []
    ):
        return None
    annotations = get(f"check-runs/{job['id']}/annotations")
    if [item["message"] for item in annotations] != [UNASSIGNED]:
        return None

    # A new commit may have arrived while the old job sat in GitHub's queue.
    if run["event"] == "pull_request" and len(run["pull_requests"]) == 1:
        pr = get(f"pulls/{run['pull_requests'][0]['number']}")
        if pr["state"] == "open" and pr["head"]["sha"] == run["head_sha"]:
            return job["id"]
    elif run["event"] == "push" and run["head_branch"] == "main":
        if get("git/ref/heads/main")["object"]["sha"] == run["head_sha"]:
            return job["id"]
    return None


def main():
    repo = os.environ["GITHUB_REPOSITORY"]
    run = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())["workflow_run"]

    def get(path):
        return json.loads(subprocess.check_output(["gh", "api", f"repos/{repo}/{path}"]))

    job_id = candidate(repo, run, get)
    if job_id is not None:
        print(f"Retrying unassigned Mac job {job_id}")
        subprocess.run(
            ["gh", "api", "--method", "POST", f"repos/{repo}/actions/jobs/{job_id}/rerun"],
            check=True,
        )
    else:
        print("No unassigned Mac job eligible for retry.")


if __name__ == "__main__":
    main()
