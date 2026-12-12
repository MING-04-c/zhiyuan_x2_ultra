selector_to_html = {"a[href=\"#aimdk-build\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">4.5 </span>\u9996\u6b21\u8fd0\u884c\u524d\uff1a\u6784\u5efa SDK<a class=\"headerlink\" href=\"#aimdk-build\" title=\"Link to this heading\">\uf0c1</a></h1>", "a[href=\"#id2\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">4.6.2 </span>\u63a7\u5236\u673a\u5668\u4eba\u6325\u624b<a class=\"headerlink\" href=\"#id2\" title=\"Link to this heading\">\uf0c1</a></h2><p>\u63a7\u5236\u673a\u5668\u4eba\u5207\u6362\u81f3 <span class=\"highlight-target\">\u7a33\u5b9a\u7ad9\u7acb(\u529b\u63a7\u7ad9\u7acb)\u6a21\u5f0f</span>, \u53c2\u8003\u72b6\u6001\u6d41\u8f6c\u56fe\u5b8c\u6210</p>", "a[href=\"#aimdk-run\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">4.6 </span>\u8fd0\u884c\u4e00\u4e2a\u4ee3\u7801\u793a\u4f8b<a class=\"headerlink\" href=\"#aimdk-run\" title=\"Link to this heading\">\uf0c1</a></h1><h2><span class=\"section-number\">4.6.1 </span>\u83b7\u53d6\u673a\u5668\u4eba\u7684\u5f53\u524d\u72b6\u6001<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h2><p><strong>\u8f93\u51fa\u793a\u4f8b</strong></p><p>\u5982\u679c\u4f60\u770b\u5230\u5982\u4e0b\u8f93\u51fa\uff0c\u8bf4\u660e\u4f60\u5df2\u6210\u529f\u4e0e\u673a\u5668\u4eba\u5efa\u7acb\u901a\u4fe1\uff0c\u5e76\u83b7\u53d6\u5230\u4e86\u673a\u5668\u4eba\u7684\u5f53\u524d\u8fd0\u52a8\u6a21\u5f0f\u3002</p>", "a[href=\"container_dev.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">4.4 </span>\u5728\u5bb9\u5668\u4e2d\u5f00\u53d1<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>\u4f7f\u7528\u5bb9\u5668\u9694\u79bb\u5f00\u53d1\u73af\u5883\uff0c\u907f\u514d\u6c61\u67d3\u673a\u5668\u4eba\u4e3b\u7cfb\u7edf\u3001\u4fbf\u4e8e\u591a\u7248\u672c\u5e76\u5b58\u3002</strong></p><p>\u5bb9\u5668\u901a\u8fc7 bind-mount \u76f4\u63a5\u6302\u8f7d\u5bbf\u4e3b\u673a\uff08\u5373\u5f00\u53d1\u8ba1\u7b97\u5355\u5143\uff09\u7684 SDK \u76ee\u5f55\uff0c\u5728\u5f00\u53d1\u8ba1\u7b97\u5355\u5143\u4e0a\u7684\u4fee\u6539\u4f1a\u5b9e\u65f6\u540c\u6b65\u5230\u5bb9\u5668\u5185\uff0c\u7f16\u8bd1\u4ea7\u7269\u4ea6\u7136\u3002</p>", "a[href=\"#id1\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">4.6.1 </span>\u83b7\u53d6\u673a\u5668\u4eba\u7684\u5f53\u524d\u72b6\u6001<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h2><p><strong>\u8f93\u51fa\u793a\u4f8b</strong></p><p>\u5982\u679c\u4f60\u770b\u5230\u5982\u4e0b\u8f93\u51fa\uff0c\u8bf4\u660e\u4f60\u5df2\u6210\u529f\u4e0e\u673a\u5668\u4eba\u5efa\u7acb\u901a\u4fe1\uff0c\u5e76\u83b7\u53d6\u5230\u4e86\u673a\u5668\u4eba\u7684\u5f53\u524d\u8fd0\u52a8\u6a21\u5f0f\u3002</p>"}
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
