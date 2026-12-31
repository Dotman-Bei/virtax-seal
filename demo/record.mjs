import http from 'node:http';
import {recordDemo} from './capture.mjs';
import {showCard} from './cards.mjs';
import {startShowcaseServer} from './server.mjs';

function probeUp(url) {
  return new Promise((resolve) => {
    const req = http.get(`${url}/health`, {timeout: 800}, (res) => {
      res.resume();
      resolve(res.statusCode === 200);
    });
    req.on('error', () => resolve(false));
    req.on('timeout', () => {
      req.destroy();
      resolve(false);
    });
  });
}

let ownedServer = null;
if (!(await probeUp('http://127.0.0.1:4173'))) {
  ownedServer = await startShowcaseServer({port: 4173, host: '127.0.0.1'});
}

try {
  await recordDemo(async ({page, plan, scene, pointer}) => {
    // S0 — Title Card
    await scene('s0', async () => {
      await showCard(page, 'title', {
        project: 'virtax-seal',
        claim: 'Fork-safe zero-trust workload identity, secretless outbound proxy & anti-clone signing enclave for Virtax v0.1.27',
      });
      await page.locator('h1.name', {hasText: 'virtax-seal'}).waitFor();
    });

    // S1 — The 90ms CoW Fork Hazard & Hypervisor Boundary
    await scene(
      's1',
      async () => {
        await page.goto(`${plan.baseUrl}/#architecture`, {waitUntil: 'load'});
        await page.waitForTimeout(1600);
        await pointer.click('#btn-boundary-shield');
        const active = page.locator('#arch-shield-active');
        await active.waitFor();
        await page.waitForTimeout(2200);
        await pointer.move('#arch-box-clone');
      },
      {
        reset: async () => {
          await page.goto(`${plan.baseUrl}/#architecture`, {waitUntil: 'load'});
        },
      }
    );

    // S2 — Captured Live Run #52867707692 — Zero-Secret Parent Boot
    await scene(
      's2',
      async () => {
        await pointer.click('#nav-terminal');
        await page.waitForTimeout(700);
        await pointer.click('#btn-play-boot');
        await page.locator('#step-row-4').waitFor({timeout: 8000});
        await page.waitForTimeout(1800);
        await pointer.move('#boot-audit-card');
      },
      {
        reset: async () => {
          await page.goto(`${plan.baseUrl}/#terminal`, {waitUntil: 'load'});
        },
      }
    );

    // S3 — Lifecycle Hooks — 0ms Scrub, 19ms Fork Hygiene, 11ms Wake
    await scene(
      's3',
      async () => {
        await pointer.click('#nav-hooks');
        await page.waitForTimeout(700);
        await pointer.click('#btn-show-hooks');
        await page.locator('#hooks-verified-badge').waitFor();
        await page.waitForTimeout(1800);
        await pointer.move('#hook-card-2');
      },
      {
        reset: async () => {
          await page.goto(`${plan.baseUrl}/#hooks`, {waitUntil: 'load'});
        },
      }
    );

    // S4 — Money Shot — 3 Clone Attacks Blocked at Hypervisor (403)
    await scene(
      's4',
      async () => {
        await pointer.click('#nav-quarantine');
        await page.waitForTimeout(900);
        await pointer.click('#btn-run-attacks');
        await page.locator('#attacks-blocked-banner').waitFor({timeout: 8000});
        await page.waitForTimeout(2200);
        await pointer.move('#atk-2');
        await page.waitForTimeout(1800);
        await pointer.move('#parent-col-card');
      },
      {
        reset: async () => {
          await page.goto(`${plan.baseUrl}/#quarantine`, {waitUntil: 'load'});
        },
      }
    );

    // S5 — Lineage Tree, Scoped Promotion & Live Hosted.Call Revoke
    await scene(
      's5',
      async () => {
        await pointer.click('#nav-lineage');
        await page.waitForTimeout(700);
        await pointer.click('#btn-show-revoke');
        await page.locator('#epoch-fence-badge').waitFor({timeout: 8000});
        await page.waitForTimeout(1800);
        await pointer.move('#revoke-card');
      },
      {
        reset: async () => {
          await page.goto(`${plan.baseUrl}/#lineage`, {waitUntil: 'load'});
        },
      }
    );

    // S6 — 11/11 Live Invariants in 7.85s · Public GHCR Drop-In
    await scene(
      's6',
      async () => {
        await pointer.click('#nav-summary');
        await page.waitForTimeout(700);
        await pointer.click('#btn-show-ghcr');
        await page.locator('#summary-all-passed').waitFor();
        await page.waitForTimeout(1500);
        await pointer.move('#ghcr-panel');
      },
      {
        reset: async () => {
          await page.goto(`${plan.baseUrl}/#summary`, {waitUntil: 'load'});
        },
      }
    );

    // S7 — Outro Card
    await scene('s7', async () => {
      await showCard(page, 'outro', {
        repo: 'https://github.com/Dotman-Bei/virtax-seal',
        track: 'virtax Holiday Hackathon · Host & Guest Services · Zero-Trust Fork Safety',
      });
      await page.locator('p.repo', {hasText: 'https://github.com/Dotman-Bei/virtax-seal'}).waitFor();
    });
  });
} finally {
  if (ownedServer) {
    await ownedServer.close();
  }
}
