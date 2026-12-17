
(async () => {
    const data = {};
    const handles = [];

    try {
        handles.push(
            SteamClient.Downloads.RegisterForDownloadOverview(o => {
                const {history, ...overview} = o;
                data.overview = overview;
            })
        );

        handles.push(
            SteamClient.Downloads.RegisterForDownloadItems((active, items) => {
                data.downloading = active;
                data.items = items;
            })
        );

        await new Promise(resolve => setTimeout(resolve, 1500));
        return JSON.stringify(data);
    } finally {
        for (const handle of handles) {
            handle?.unregister?.();
        }
    }
})()
