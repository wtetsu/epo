import os
import sys
import json
import random
import argparse
import subprocess
from datetime import datetime
from zoneinfo import available_timezones, reset_tzpath, ZoneInfo
from typing import Callable, Any


def main(epo_path: str, repeat: int, timezone_exclusions: set[str]):
    # Use only the pinned tzdata package (requirements.txt), not the OS time zone database,
    # so that the expected values come from the same IANA release that chrono-tz bundles
    reset_tzpath([])

    ok_num = 0
    max_epoch = int(datetime.now().timestamp())

    timezones = [t for t in available_timezones(
    ) if t not in timezone_exclusions]
    runner = make_test_runner(epo_path, timezones, max_epoch)

    for i in range(1, repeat+1):
        r = runner(random.randint(1, 100), random.randint(1, 10))
        if r:
            ok_num += 1
        if i % 10 == 0 or i == repeat:
            print(f"✅ {ok_num: >3}  💀 {i-ok_num: >3}")

    if ok_num == repeat:
        print("All tests passed")
        sys.exit(0)
    else:
        print(f"{repeat-ok_num} tests failed")
        sys.exit(1)


def make_test_runner(epo_path: str, available_timezones: list[str], max_epoch: int) -> Callable[[int, int], bool]:
    def test_runner(epoch_num: int, timezone_num: int):
        epochs = [random.randint(315532800, max_epoch) for _ in range(epoch_num)]
        timezones = random.sample(available_timezones, timezone_num)
        return run_and_compare(epo_path, epochs, timezones)
    return test_runner


def run_and_compare(epo_path: str, epochs: list[int], timezones: list[str]) -> bool:
    actual = run_epo(epo_path, epochs, timezones)
    expected = generate_cross_check_data(epochs, timezones)

    ok = actual == expected

    if not ok:
        print(" ".join([str(e) for e in epochs] + [t for t in timezones]))
        print("# actual")
        print(actual)
        print("# expected")
        print(expected)

    return actual == expected


def run_epo(epo_path: str, epochs: list[int], timezones: list[str]) -> str:
    command = [epo_path, "-p", *map(str, epochs), *timezones]
    r = subprocess.run(command, capture_output=True, text=True)
    if r.returncode != 0:
        print(r.stderr, file=sys.stderr)
    return r.stdout


def generate_cross_check_data(epochs: list[int], timezones: list[str]) -> str:
    result = ""
    for e in epochs:
        dates = [epoch_to_datestr(e, tz) for tz in timezones]
        result += " ".join([str(e), *dates]) + "\n"
    return result


def epoch_to_datestr(epoch: int, tzname: str) -> str:
    dt = datetime.fromtimestamp(epoch, tz=ZoneInfo(tzname))
    return dt.strftime('%Y-%m-%dT%H:%M:%S%z')


def load_config(config_path) -> dict[str, Any]:
    config = None
    with open(config_path) as file:
        config = json.load(file)

    return config


if __name__ == "__main__":
    config = load_config(
        f"{os.path.abspath(os.path.dirname(sys.argv[0]))}/arbitrary_tests.json")

    parser = argparse.ArgumentParser()
    parser.add_argument("--epo", default="epo", type=str)
    parser.add_argument("--repeat", default=1000, type=int)
    args = parser.parse_args()

    main(args.epo, args.repeat, set(config["timezoneExclusions"]))
