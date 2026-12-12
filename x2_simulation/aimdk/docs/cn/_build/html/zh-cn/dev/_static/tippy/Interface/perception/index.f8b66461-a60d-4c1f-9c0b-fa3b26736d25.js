selector_to_html = {"a[href=\"SLAM.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.5.2 </span>SLAM\uff08\u9009\u88c5\uff09<a class=\"headerlink\" href=\"#slam\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>SLAM\uff08\u540c\u6b65\u5b9a\u4f4d\u4e0e\u5efa\u56fe\uff09\u6a21\u5757\u63d0\u4f9b\u5730\u56fe\u6784\u5efa\u3001\u5730\u56fe\u83b7\u53d6\u548c\u91cd\u5b9a\u4f4d\u63a5\u53e3\uff0c\u652f\u6301\u673a\u5668\u4eba\u5728\u672a\u77e5\u73af\u5883\u4e2d\u5efa\u7acb\u5730\u56fe\u5e76\u57fa\u4e8e\u5df2\u6709\u5730\u56fe\u8fdb\u884c\u7cbe\u786e\u5b9a\u4f4d\u3002</strong></p>", "a[href=\"navigation.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.5.3 </span>\u5bfc\u822a\uff08\u9009\u88c5\uff09<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>\u5bfc\u822a\u6a21\u5757\u63d0\u4f9b\u8def\u5f84\u89c4\u5212\u4e0e\u81ea\u4e3b\u5bfc\u822a\u63a5\u53e3\uff0c\u652f\u6301\u673a\u5668\u4eba\u5728\u5df2\u77e5\u5730\u56fe\u4e2d\u6267\u884c\u70b9\u5230\u70b9\u5bfc\u822a\u4efb\u52a1\uff0c\u5e76\u652f\u6301\u6682\u505c\u3001\u6062\u590d\u3001\u505c\u6b62\u7b49\u4efb\u52a1\u63a7\u5236\u64cd\u4f5c\u3002</strong></p>", "a[href=\"visualization.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.5.4 </span>\u6570\u636e\u53ef\u89c6\u5316<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><h2>Foxglove \u53ef\u89c6\u5316<a class=\"headerlink\" href=\"#foxglove\" title=\"Link to this heading\">\uf0c1</a></h2><p><strong>\u4f7f\u7528 Foxglove Studio \u5bf9\u673a\u5668\u4eba\u8bdd\u9898\u6570\u636e\u8fdb\u884c\u5b9e\u65f6\u53ef\u89c6\u5316\u3002</strong></p><p>\u673a\u5668\u4eba\u7aef\u8fd0\u884c <code class=\"docutils literal notranslate\"><span class=\"pre\">foxglove_bridge</span></code>\uff0c\u5c06\u8bdd\u9898\u6570\u636e\u901a\u8fc7 WebSocket \u53d1\u5e03\uff1b\u4e0a\u4f4d\u673a\uff08PC\uff09\u8fd0\u884c Foxglove \u5ba2\u6237\u7aef\u8ba2\u9605\u5e76\u53ef\u89c6\u5316\u3002\u4e24\u8005\u9700\u5904\u4e8e\u540c\u4e00\u7f51\u7edc\u4e2d\u3002</p>", "a[href=\"vision.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.5.1 </span>\u89c6\u89c9(\u5f85\u5f00\u653e)<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1>", "a[href=\"#id1\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.5 </span>\u611f\u77e5\u6a21\u5757\uff08\u9009\u88c5\uff09<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>\u667a\u5143\u673a\u5668\u4ebaX2 SDK\u611f\u77e5\u6a21\u5757 - \u63d0\u4f9b\u591a\u6a21\u6001\u611f\u77e5\u80fd\u529b</strong></p>"}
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
