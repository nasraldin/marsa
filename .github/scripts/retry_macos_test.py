"""Exercise GitHub's unassigned-runner and superseded-run responses offline."""

import unittest

import retry_macos


class RetryMacTest(unittest.TestCase):
    def setUp(self):
        self.repo = "owner/repo"
        self.run = {
            "id": 123,
            "run_attempt": 1,
            "path": ".github/workflows/tier1.yml",
            "event": "pull_request",
            "pull_requests": [{"number": 7}],
            "head_repository": {"full_name": self.repo},
            "head_sha": "abc",
            "head_branch": "feature",
        }
        self.mac = {
            "id": 456,
            "name": "Verify (xcode-27)",
            "labels": ["xcode-27"],
            "conclusion": "cancelled",
            "run_attempt": 1,
            "runner_id": 0,
            "steps": [],
        }
        self.other = {"conclusion": "success"}
        self.pr = {"state": "open", "head": {"sha": "abc"}}
        self.responses = {
            "actions/runs/123/jobs": {"jobs": [self.other, self.mac], "total_count": 2},
            "check-runs/456/annotations": [{
                "message": "The job was not acquired by Runner of type hosted even after multiple attempts"
            }],
            "pulls/7": self.pr,
            "git/ref/heads/main": {"object": {"sha": "abc"}},
        }

    def candidate(self):
        return retry_macos.candidate(self.repo, self.run, self.responses.__getitem__)

    def test_only_unassigned_job_on_current_pr_or_main(self):
        self.assertEqual(self.candidate(), 456)
        self.run.update(event="push", head_branch="main", pull_requests=[])
        self.assertEqual(self.candidate(), 456)
        self.responses["git/ref/heads/main"]["object"]["sha"] = "new"
        self.assertIsNone(self.candidate())

    def test_no_retry_for_superseded_or_manual_cancellation(self):
        self.responses["check-runs/456/annotations"].append({"message": "Cancelled by user"})
        self.assertIsNone(self.candidate())
        self.responses["check-runs/456/annotations"] = []
        self.assertIsNone(self.candidate())
        self.responses["check-runs/456/annotations"] = [
            {"message": "Canceling since a higher priority waiting request for tier1-7 exists"}
        ]
        self.assertIsNone(self.candidate())

    def test_recheck_head_before_retry(self):
        self.pr["head"]["sha"] = "new"
        self.assertIsNone(self.candidate())
        self.pr.update(state="closed", head={"sha": "abc"})
        self.assertIsNone(self.candidate())

    def test_no_retry_after_assignment_execution_or_failure(self):
        for change in ({"runner_id": 9}, {"steps": [{}]}, {"conclusion": "failure"},
                       {"labels": ["self-hosted"]}, {"run_attempt": 2}):
            with self.subTest(change=change):
                self.responses["actions/runs/123/jobs"]["jobs"][1] = self.mac | change
                self.assertIsNone(self.candidate())
        self.responses["actions/runs/123/jobs"]["jobs"][1] = self.mac
        self.other["conclusion"] = "failure"
        self.assertIsNone(self.candidate())

    def test_no_retry_for_fork_different_workflow_or_second_attempt(self):
        initial = self.run
        for change in ({"head_repository": {"full_name": "fork/repo"}},
                       {"path": "other.yml"}, {"run_attempt": 2},
                       {"pull_requests": []}, {"event": "push"}):
            with self.subTest(change=change):
                self.run = initial | change
                self.assertIsNone(self.candidate())

    def test_no_retry_for_incomplete_job_list(self):
        self.responses["actions/runs/123/jobs"]["total_count"] = 3
        self.assertIsNone(self.candidate())


if __name__ == "__main__":
    unittest.main()
