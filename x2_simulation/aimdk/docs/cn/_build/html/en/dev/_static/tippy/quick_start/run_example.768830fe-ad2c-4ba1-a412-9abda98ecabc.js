selector_to_html = {"a[href=\"#aimdk-run\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">4.6 </span>Run an Example Program<a class=\"headerlink\" href=\"#aimdk-run\" title=\"Link to this heading\">\uf0c1</a></h1><h2><span class=\"section-number\">4.6.1 </span>Get the Robot\u2019s Current State<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h2><p><strong>Sample Output</strong></p><p>If you see the following output, you have successfully connected to the robot and retrieved its current Locomotion Mode.</p>", "a[href=\"container_dev.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">4.4 </span>Develop in a Container<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>Use containers to isolate the development environment, avoid polluting the robot\u2019s main system, and support multiple SDK versions side by side.</strong></p><p>The container bind-mounts the host\u2019s (i.e. the development computing unit\u2019s) SDK directory directly. Edits on the development computing unit are synced into the container in real time, and build artifacts are synced back.</p>", "a[href=\"#aimdk-build\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">4.5 </span>Before Your First Run: Build the SDK<a class=\"headerlink\" href=\"#aimdk-build\" title=\"Link to this heading\">\uf0c1</a></h1>", "a[href=\"#id2\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">4.6.2 </span>Control the Robot to Wave<a class=\"headerlink\" href=\"#id2\" title=\"Link to this heading\">\uf0c1</a></h2><p>Switch the robot to <span class=\"highlight-target\">Stable Standing Mode (Force-Control Stand)</span>. Please refer to the state transition diagram.</p>", "a[href=\"#id1\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">4.6.1 </span>Get the Robot\u2019s Current State<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h2><p><strong>Sample Output</strong></p><p>If you see the following output, you have successfully connected to the robot and retrieved its current Locomotion Mode.</p>"}
skip_classes = ["headerlink", "sd-stretched-link"]

window.onload = function () {
    for (const [select, tip_html] of Object.entries(selector_to_html)) {
        const links = document.querySelectorAll(` ${select}`);
        for (const link of links) {
            if (skip_classes.some(c => link.classList.contains(c))) {
                continue;
            }

            tippy(link, {
                content: tip_html,
                allowHTML: true,
                arrow: true,
                placement: 'auto-start', maxWidth: 500, interactive: false, theme: 'material', duration: [300, 200], delay: [200, 100],

            });
        };
    };
    console.log("tippy tips loaded!");
};
