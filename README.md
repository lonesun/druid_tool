# `druid_tool`

This project is still in an early development stage and is more of a repo for experimenting with the `xilem` crate and various Rust concepts. The name doesn't necessarily indicate anything specific, but I always liked the sound of `druid`. That crate might be abandoned, but druids are still pretty cool on the whole.

## Key features of this repo

The repo, at least for the time being, is split into two main branches: `master` and `master-xilem_fork`. The former uses `xilem 0.4.0`, while the latter utilises a local/vendored version, which as of `2026-12-26` is version `0.5.0`.

<table>
  <tr>
    <td>
        <img src="docs/branch(master).png" alt="master branch">
        <p>master</p>
    </td>
    <td>
        <img src="docs/branch(master-xilem_fork).png" alt="xilem fork">
        <p>master-xilem_fork</p>
    </td>
  </tr>
</table>

It really interests me to see how the two branches differ visually, even though they are almost identical code-wise.

I'm still a novice with Rust and software design in general, and so any changes to the vendored `xilem` crate are almost guaranteed to be unpolished and experimental, but that's part of the learning process. I enjoy experimenting and learning as I go, and it dawned on me that the best way to learn deeply is by tinkering with the dependencies themselves.

One of the side-goals of this repo will be to get the two branches to look as similar as possible, visually speaking, since just a cursory glance at the images reveals how much a single version bump can alter things.
