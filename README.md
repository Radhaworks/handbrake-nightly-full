<h1 align="center">Handbrake Nightly Full - Video Transcoder and Batch Queue Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-6366f1?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>video compression, batch encoding, preset management, nightly builds, Windows transcoding</i></p>

<p align="center"><img src="./assets/cover.png" alt="Handbrake Nightly Full on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Grab the Installer</h2>

<p align="center">
  <a href="https://radhaworks.github.io/handbrake-nightly-full/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance video editor who has run Handbrake Nightly Full on a Windows workstation for about four years, mostly converting client footage, compressing deliverables, and pushing overnight batch queues for small production houses.

## Opening question

> Q: What does a normal day with Handbrake Nightly Full look like for you?

Most mornings start with a folder of camera files that need to become something a client can actually open. I drop them into the queue, pick a preset, and let Handbrake Nightly Full chew through it while I do other work. The queue is the whole reason I stay on the nightly builds.

## On the workflow

> Q: How do you start a project in Handbrake Nightly Full?

I load the source folder first and check the scanned title list before touching anything. If it is a series of clips, I add them all to the queue in one pass and let the preset picker set the base encode. Getting the title selection right at the start saves a re-run later.

> Q: What does the middle of a session usually involve?
​
That is where the queue panel earns its keep. I reorder jobs, pause the one that is hogging the GPU, and tweak the video tab for the problem clip while everything else keeps running. Usually it is a bitrate nudge or turning on a filter, nothing dramatic.

> Q: How do you finish and deliver?

I check the completed jobs in the queue, confirm the output folder and file names are what the client expects, then export the preset so the next batch matches. If something looks off in the preview, I re-queue just that item rather than the whole set.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Presets | worth building your own early |
| Nightly builds | fine for daily work, keep a stable copy |
| Bitrate | lower than you think is usually right |
| Filters | leave most of them off |
| Queue order | sort by size, not by name |

## Closing question

> Q: What would you tell someone starting with Handbrake Nightly Full today?
​
Save your own preset before you encode anything real. Spend ten minutes on the video and audio tabs, name it clearly, and export it. Every later job becomes a two-click affair, and you stop second-guessing settings under deadline pressure.

## Notes

Handbrake is the name of the underlying open source transcoder, and Handbrake Nightly Full refers to the nightly build channel distributed for Windows. Check the project's own licensing and release notes for the build you run.

<!-- m:e08aed01ce -->
