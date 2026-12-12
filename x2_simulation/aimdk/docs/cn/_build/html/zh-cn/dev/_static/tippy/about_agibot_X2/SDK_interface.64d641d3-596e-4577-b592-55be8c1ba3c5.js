selector_to_html = {"a[href=\"user_debug_interface.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.4 </span>\u7528\u6237\u8c03\u8bd5\u63a5\u53e3<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p>\u4e0d\u540c\u7248\u672c\u7684 USB \u63a5\u53e3\u6570\u91cf\u4e0e\u5f62\u6001\u5b58\u5728\u5dee\u5f02\uff0c\u63a5\u5165\u5916\u8bbe\u524d\u8bf7\u5148\u786e\u8ba4\u672c\u673a\u7248\u672c\u3002\u5404\u7248\u672c USB \u63a5\u53e3\u603b\u89c8\uff1a</p>", "a[href=\"#id1\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.5 </span>\u4e8c\u6b21\u5f00\u53d1\u63a5\u53e3<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1>", "a[href=\"#img-x2-sdk-interface\"]": "<figure class=\"align-left\" id=\"img-x2-sdk-interface\">\n<a class=\"reference internal image-reference\" href=\"../_images/SDK_interface.png\"><img alt=\"\u7075\u7280 X2 Ultra \u65d7\u8230\u7248 \u4e8c\u6b21\u5f00\u53d1\u63a5\u53e3\u5e03\u5c40\u793a\u610f\" src=\"../_images/SDK_interface.png\" style=\"width: 100%;\"/>\n</a>\n<figcaption>\n<p><span class=\"caption-text\">\u7075\u7280 X2 Ultra \u65d7\u8230\u7248 \u4e8c\u6b21\u5f00\u53d1\u63a5\u53e3\u5e03\u5c40\u793a\u610f</span><a class=\"headerlink\" href=\"#img-x2-sdk-interface\" title=\"Link to this image\">\uf0c1</a></p>\n</figcaption>\n</figure>"}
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
