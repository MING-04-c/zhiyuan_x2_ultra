selector_to_html = {"a[href=\"#id1\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><i class=\"fa fa-laptop-code\"></i> Simulation and Reinforcement Learning<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>Two simulation / reinforcement-learning pipelines for the AgiBot X2 \u2014 pick one based on your use case</strong></p><p>This chapter brings together two independent pipelines related to simulation and reinforcement learning on the AgiBot X2. They target different use cases and use different code repositories and ways of running; <strong>they do not depend on each other \u2014 pick the one you need</strong>. Do not drive the same simulation or the same robot with more than one pipeline at the same time.</p>", "a[href=\"../rl_index.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\">X2 RL Deployment<a class=\"headerlink\" href=\"#x2-rl-deployment\" title=\"Link to this heading\">\uf0c1</a></h1>", "a[href=\"../sim_index.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\">X2 Sim + MC Deployment<a class=\"headerlink\" href=\"#x2-sim-mc-deployment\" title=\"Link to this heading\">\uf0c1</a></h1>"}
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
