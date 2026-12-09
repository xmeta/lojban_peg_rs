#!/usr/bin/env python3
"""Generate or verify a machine-readable summary of a published CI artifact."""
import argparse
from collections import Counter
import json
from pathlib import Path

from run import NAMES, summary, render_verified, sha
from verify_artifact import verify, check


def aggregate(directory):
    raw_path = directory / 'raw.json'
    report_path = directory / 'external-parsers.md'
    raw = json.loads(raw_path.read_bytes())
    revision = raw['implementations']['peg']['revision']
    run_id = raw['environment']['github_run_id']
    check(isinstance(run_id, str) and run_id.isdecimal(), 'not a CI artifact')
    verify(raw, revision, run_id)
    check(report_path.read_bytes() == render_verified(raw).encode('utf-8'), 'report mismatch')
    cases = raw['cases']
    counts = {name: dict(Counter(r['status'] for case in cases for r in case['runs'][name]))
              for name in NAMES}
    details = []
    for case in cases:
        stats = {name: summary(case['runs'][name]) for name in NAMES}
        common = case['expected'] == 'accept' and all(s['timing'] is not None for s in stats.values())
        row = {k: case[k] for k in ('id', 'group', 'expected', 'bytes', 'sha256')}
        row['common_success'] = common
        row['engines'] = stats
        if common:
            base = stats['peg']['timing']['p50_ns']
            row['p50_ratio_to_peg'] = {name: stats[name]['timing']['p50_ns'] / base for name in NAMES}
        details.append(row)
    return {
        'schema': 1, 'measured_revision': revision, 'github_run_id': run_id,
        'raw_sha256': sha(raw_path), 'report_sha256': sha(report_path),
        'case_count': len(cases), 'process_count': sum(sum(c.values()) for c in counts.values()),
        'sample_count': sum(len(r.get('samples_ns', [])) for case in cases
                            for rows in case['runs'].values() for r in rows),
        'verdict_counts': counts,
        'common_success_case_count': sum(row['common_success'] for row in details),
        'cases': details,
    }


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('directory', type=Path)
    p.add_argument('--check', action='store_true')
    args = p.parse_args()
    result = aggregate(args.directory)
    data = (json.dumps(result, ensure_ascii=False, indent=2, sort_keys=True,
                       allow_nan=False) + '\n').encode('utf-8')
    path = args.directory / 'aggregate.json'
    if args.check:
        check(path.read_bytes() == data, 'aggregate differs from raw')
    else:
        with path.open('xb') as f:
            f.write(data)
    print(f"Verified {result['case_count']} cases, {result['process_count']} processes, "
          f"{result['sample_count']} samples, {result['common_success_case_count']} common successes")


if __name__ == '__main__':
    main()
