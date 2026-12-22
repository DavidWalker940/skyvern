<h1 align="center">Skyvern - Natural Language Browser Automation on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a7ea4?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Skyvern - browser automation, AI agents, prompt driven workflows, Windows desktop</i></p>

<p align="center"><img src="./assets/cover.png" alt="Skyvern on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup Assistant</h2>

<p align="center">
  <a href="https://davidwalker940.github.io/skyvern/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A quality assurance engineer at a small e-commerce agency, using Skyvern for about eight months to automate checkout, login, and order tracking flows across dozens of client sites.

> Q: What does a typical day with Skyvern look like for you?

Most mornings I run the same handful of browser tasks against staging sites: login, add to cart, confirm the order email appears. I write the task as a prompt in the Skyvern web UI, hit run, and read the screenshot log afterward. The screenshots are what I trust, not the success banner.

## On the workflow

> Q: How do you start a new automation in Skyvern?
​
I open the task editor, write the goal in plain language, then set the starting URL and any data I want passed in. I keep the first prompt deliberately short, just the goal, and only add steps when the agent misreads the page. First runs are usually slightly wrong.
​
> Q: What do you actually do in the middle of a working session?

I watch the live run view and the screenshot timeline. When the agent picks the wrong button, I stop the run, tweak the prompt wording, and rerun from a saved task. The workflow editor helps when I need a branch for a cookie banner or a regional popup.

> Q: How do you wrap up and hand work off?

I export the task definition as JSON and store it in the client's repo with a short note on which URLs it covers. The run history and screenshots get shared as evidence that the flow worked, which keeps the handoff to the QA lead simple.

## Hot takes
​
| Topic | Hot take |
| --- | --- |
| Prompt length | shorter beats longer |
| Screenshot log | worth learning early |
| Selectors | overrated in 2026 |
| Local runs | best kept at defaults |
| Retries | two is plenty |

## Closing question

> Q: What would you tell someone starting with Skyvern today?

Name every task clearly and enable screenshot logging from the first run, because a named task plus a screenshot trail is the only way you'll debug a flaky flow six weeks later. Skip the urge to over-engineer prompts before the first run completes.

## Notes
​
Skyvern is developed by Skyvern AI. Windows, GitHub, and any other product names mentioned are trademarks of their respective owners. This page is an independent write-up and is not affiliated with or endorsed by the Skyvern project.

<!-- m:ee6f9b662f -->

