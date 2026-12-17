
    (async () => {
        const enabled = ENABLED;
        let overview = null;

        const handle =
            SteamClient.Downloads.RegisterForDownloadOverview(
                o => { overview = o; }
            );

        const sleep = ms =>
            new Promise(resolve => setTimeout(resolve, ms));

        try {
            for (let i = 0; i < 10 && !overview; i++)
                await sleep(100);

            if (!overview || overview.remote_client_id !== "0")
                throw new Error("Local Steam unavailable");

            if (overview.paused !== !enabled) {
                SteamClient.Downloads.EnableAllDownloads(
                    enabled, "0"
                );
            }

            for (let i = 0; i < 20; i++) {
                if (overview.remote_client_id === "0" &&
                    overview.paused === !enabled) {
                    return JSON.stringify({
                        overview: {paused: overview.paused},
                        confirmed: true
                    });
                }

                await sleep(100);
            }

            return JSON.stringify({
                overview: {},
                confirmed: false
            });
        } finally {
            handle?.unregister?.();
        }
    })()
