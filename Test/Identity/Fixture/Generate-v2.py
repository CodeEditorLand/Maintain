#!/usr/bin/env python3
"""Generate the schema-2 identity vectors in this directory.

This is the independent implementation the crate replays: it writes
`Cases-v2.json`, which states the canonical bytes and the full build key of each
schema-2 record under both published profiles, plus the recorded NEIL Batch 04
vectors the Neil profile must reproduce.

The Identity profile is declaration order with the 0x0A separator. The Neil
profile is sorted object keys with the 0x00 separator, ASCII object keys and no
floats. The domain namespace of a schema-2 record names both the schema and the
profile: `Land.Identity.Build.v2.<Profile>`.

Run it from this directory:

    python3 Generate-v2.py

The output is deterministic; a diff means the derivation moved.
"""

from hashlib import sha256
import json
from pathlib import Path

ROOT = Path(__file__).parent

HEX = "0" * 64


def digest(value: str) -> str:
    return sha256(value.encode()).hexdigest()


def canonical(value, profile: str) -> bytes:
    if profile == "Identity":
        text = json.dumps(
            value, ensure_ascii=False, separators=(",", ":"), allow_nan=False
        )
    else:
        text = json.dumps(
            value,
            sort_keys=True,
            ensure_ascii=False,
            separators=(",", ":"),
            allow_nan=False,
        )

    return text.encode()


def key(domain: str, value, profile: str) -> str:
    separator = b"\x0a" if profile == "Identity" else b"\x00"

    return sha256(domain.encode() + separator + canonical(value, profile)).hexdigest()


def domain(question: str, profile: str) -> str:
    return f"Land.Identity.{question}.v2.{profile}"


def record(name: str, revision: str, dependency: str, composition: str, configuration: str, version: str = "0.0.1", coverage: str = "Complete") -> dict:
    def field(value: str, word: str) -> dict:
        return {"Digest": value, "Coverage": word}

    return {
        "Schema": 2,
        "Product": "Maintain",
        "Version": version,
        "Revision": field(revision, "Complete"),
        "Dependency": field(dependency, "Complete"),
        "Composition": field(composition, coverage),
        "Configuration": field(configuration, coverage),
    }


REVISION = "bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36"
REVISION_DIRTY = "1ec40a4acca7110ff9de4ec42dd5d94d7ade3cc80a83da2688f0669e4d3e4ca7"
DEPENDENCY = "e245ec96540e3c90a7ed9944835f518302284e22e405ebce93e74b6be05af054"
DEPENDENCY_MOVED = "430bb68c9657793ee90ba068e1df21611a219c15e6629504dfea30b017d0f1c1"
COMPOSITION = "f79ba8334cfc5347f664ad68a397614a37b0e2ed60717af348044fedf263d842"
COMPOSITION_MOVED = "254ea18b72901e9fe3bebcf457b1317a7cdcb0bb12ec54b788c580d661777c16"
CONFIGURATION = "87060c95fcab78e24677ceafe12c3627a2ce1a6d5c7b0217a7c1575030c208d1"
CONFIGURATION_MOVED = "3054d3cb1218157c592b7ddcd9c70399ccee60c9b60f5278bcbcbc6ffbd9bf78"

SHAPES = [
    ("Minimal", record("Minimal", REVISION, DEPENDENCY, COMPOSITION, CONFIGURATION)),
    ("Dirty", record("Dirty", REVISION_DIRTY, DEPENDENCY, COMPOSITION, CONFIGURATION)),
    ("Configuration", record("Configuration", REVISION, DEPENDENCY, COMPOSITION, CONFIGURATION_MOVED)),
    ("Composition", record("Composition", REVISION, DEPENDENCY, COMPOSITION_MOVED, CONFIGURATION)),
    ("Dependency", record("Dependency", REVISION, DEPENDENCY_MOVED, COMPOSITION, CONFIGURATION)),
    ("VersionOnly", record("VersionOnly", REVISION, DEPENDENCY, COMPOSITION, CONFIGURATION, version="0.0.2")),
    ("Partial", record("Partial", REVISION, DEPENDENCY, COMPOSITION, CONFIGURATION, coverage="Partial")),
    ("Unresolved", {
        "Schema": 2,
        "Product": "Maintain",
        "Version": "0.0.1",
        "Revision": {"Digest": REVISION, "Coverage": "Complete"},
        "Dependency": {"Digest": DEPENDENCY, "Coverage": "Complete"},
        "Composition": {"Digest": "", "Coverage": "Unresolved"},
        "Configuration": {"Digest": CONFIGURATION, "Coverage": "Complete"},
    }),
]

# The NEIL Batch 04 fixture, stored in the form its `plan`, `artifact_set` and
# `evaluation_policy` functions leave it: slots sorted by id, dependencies
# sorted, artifact paths mapped to content digests, checks sorted.
COMPOSITION_VALUE = {
    "schema": 1,
    "product": "land",
    "product_version": "0.6.0",
    "contract_revision": "1.0.0",
    "host": "desktop",
    "target": "aarch64-apple-darwin",
    "snapshot": "5b77343bd881a4f425bde1ec9979946ec1add11de02010d4c63159977bac4de8",
    "slots": [
        {
            "id": "document.save",
            "role": "Candidate",
            "implementation": "mountain.document",
            "version": "0.1.0",
            "digest": "5b88d7c28e87b6748dd488f34967299a0ae3b34f81cf72b20c44dc2a0a74229d",
            "dependencies": ["filesystem.write"],
            "probes": [],
        },
        {
            "id": "filesystem.write",
            "role": "Reference",
            "implementation": "upstream.filesystem",
            "version": "0.1.0",
            "digest": "909ce8cd6fe03d3bfea70fe7af566266627ffccf55b1508b03108f7a09c88a1c",
            "dependencies": [],
            "probes": [],
        },
    ],
}

ARTIFACT_VALUE = {
    "assets/index.html": digest("synthetic page"),
    "bin/land": digest("synthetic executable"),
}

POLICY_VALUE = {
    "schema": 1,
    "suite": "5510b3a1a323b76134b3a925a99de5f0e0195eb803438547132753478d1bedfa",
    "reference": "c63e0de8a06f344f4a53ce4284f33caae4003eee9a7dba459672880964d2a1a1",
    "target": "aarch64-apple-darwin",
    "host": "desktop",
    "checks": [
        "actual-backend",
        "contract-parity",
        "packaging",
        "performance-budget",
        "security-review",
    ],
}

# The recorded NEIL Batch 04 digests these values must reproduce.
RECORDED = {
    "Composition": "8bb06022ae11167abb442486ac09bd569c4207d23e7fbeb5295b9c7e9e0c5d28",
    "ArtifactSet": "6a26d82260ac32c6aa47305d4d766b4357b54a23dbc9367a66e10e76a341e74b",
    "Policy": "2a0904c3333d62f0cea5f1643eac297ba3d09c8923c5ed2531b73eb90c2c4fd2",
}


def main() -> None:
    cases = []

    for name, value in SHAPES:
        cases.append(
            {
                "Name": name,
                "Identity": value,
                "Canonical": {
                    "Identity": canonical(value, "Identity").decode(),
                    "Neil": canonical(value, "Neil").decode(),
                },
                "Build": {
                    profile: key(domain("Build", profile), value, profile)
                    for profile in ("Identity", "Neil")
                },
            }
        )

    neil = [
        ("Composition", "land.composition.mock.v1", COMPOSITION_VALUE),
        ("ArtifactSet", "land.artifact-set.mock.v1", ARTIFACT_VALUE),
        ("Policy", "land.evaluation-policy.mock.v1", POLICY_VALUE),
    ]

    vectors = []

    for name, space, value in neil:
        observed = key(space, value, "Neil")

        assert observed == RECORDED[name], (name, observed, RECORDED[name])

        vectors.append(
            {"Name": name, "Domain": space, "Value": value, "Digest": observed}
        )

    fixture = {
        "Vector": 2,
        "Note": "Schema-2 vectors: declaration-order Identity profile and sorted-key Neil profile.",
        "Cases": cases,
        "Neil": {
            "Source": "NEIL Batch 04 recorded vectors, replayed through the Neil profile.",
            "Vectors": vectors,
        },
    }

    (ROOT / "Cases-v2.json").write_text(
        json.dumps(fixture, indent="\t", ensure_ascii=False) + "\n"
    )

    for case in cases:
        print(case["Name"], case["Build"]["Identity"], case["Build"]["Neil"])


if __name__ == "__main__":
    main()
