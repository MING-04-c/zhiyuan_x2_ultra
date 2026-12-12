selector_to_html = {"a[href=\"../sim_index.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\">X2 Sim + MC Deployment<a class=\"headerlink\" href=\"#x2-sim-mc-deployment\" title=\"Link to this heading\">\uf0c1</a></h1>", "a[href=\"../rl_index.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\">X2 RL Deployment<a class=\"headerlink\" href=\"#x2-rl-deployment\" title=\"Link to this heading\">\uf0c1</a></h1>", "a[href=\"#id1\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><i class=\"fa fa-laptop-code\"></i> \u4eff\u771f\u4e0e\u5f3a\u5316\u5b66\u4e60<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>\u7075\u7280 X2 \u7684\u4e24\u6761\u4eff\u771f / \u5f3a\u5316\u5b66\u4e60\u94fe\u8def \u2014\u2014 \u6309\u7528\u9014\u9009\u62e9\u5176\u4e00</strong></p><p>\u672c\u7ae0\u8282\u6c47\u603b\u7075\u7280 X2 \u4e0e\u4eff\u771f\u3001\u5f3a\u5316\u5b66\u4e60\u76f8\u5173\u7684\u4e24\u5957\u72ec\u7acb\u94fe\u8def\u3002\u4e24\u8005\u9762\u5411\u4e0d\u540c\u7528\u9014\u3001\u4f7f\u7528\u4e0d\u540c\u7684\u4ee3\u7801\u4ed3\u5e93\u4e0e\u8fd0\u884c\u65b9\u5f0f\uff0c<strong>\u4e92\u4e0d\u4f9d\u8d56\uff0c\u6309\u9700\u9009\u62e9\u4e00\u6761</strong>\u3002\u540c\u4e00\u65f6\u523b\u4e0d\u8981\u7528\u591a\u6761\u94fe\u8def\u9a71\u52a8\u540c\u4e00\u4e2a\u4eff\u771f\u6216\u540c\u4e00\u53f0\u673a\u5668\u4eba\u3002</p>"}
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
