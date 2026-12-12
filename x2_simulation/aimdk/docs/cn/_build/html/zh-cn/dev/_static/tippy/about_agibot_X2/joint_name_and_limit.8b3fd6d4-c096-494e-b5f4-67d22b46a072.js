selector_to_html = {"a[href=\"#id4\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.7.3 </span>\u5934\u90e8\u53ef\u4fdd\u8bc1\u6d3b\u52a8\u7a7a\u95f4<a class=\"headerlink\" href=\"#id4\" title=\"Link to this heading\">\uf0c1</a></h2>", "a[href=\"#id6\"]": "<figure class=\"align-center\" id=\"id6\">\n<a class=\"reference internal image-reference\" href=\"../_images/robot_frame.png\"><img alt=\"\u673a\u5668\u4eba\u5750\u6807\u7cfb\u793a\u610f\u56fe\" src=\"../_images/robot_frame.png\" style=\"width: 100%;\"/>\n</a>\n<figcaption>\n<p><span class=\"caption-text\">\u673a\u5668\u4eba\u5750\u6807\u7cfb\u793a\u610f\u56fe\uff08X \u8f74\u5411\u524d\u3001Y \u8f74\u5411\u5de6\u3001Z \u8f74\u5411\u4e0a\uff0c\u6309\u53f3\u624b\u5b9a\u5219\u786e\u5b9a\u5404\u65cb\u8f6c\u8f74\u6b63\u65b9\u5411\uff09</span><a class=\"headerlink\" href=\"#id6\" title=\"Link to this image\">\uf0c1</a></p>\n</figcaption>\n</figure>", "a[href=\"#id5\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.7.4 </span>\u8170\u90e8\u6d3b\u52a8\u7a7a\u95f4<a class=\"headerlink\" href=\"#id5\" title=\"Link to this heading\">\uf0c1</a></h2>", "a[href=\"#id2\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.7.1 </span>\u624b\u81c2\u53ef\u4fdd\u8bc1\u6d3b\u52a8\u7a7a\u95f4<a class=\"headerlink\" href=\"#id2\" title=\"Link to this heading\">\uf0c1</a></h2>", "a[href=\"#id7\"]": "<figure class=\"align-center\" id=\"id7\">\n<a class=\"reference internal image-reference\" href=\"../_images/joint_name_and_limit.png\"><img alt=\"\u5173\u8282\u547d\u540d\u793a\u610f\u56fe\" src=\"../_images/joint_name_and_limit.png\" style=\"width: 100%;\"/>\n</a>\n<figcaption>\n<p><span class=\"caption-text\">\u5173\u8282\u547d\u540d\u793a\u610f\u56fe</span><a class=\"headerlink\" href=\"#id7\" title=\"Link to this image\">\uf0c1</a></p>\n</figcaption>\n</figure>", "a[href=\"#id3\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.7.2 </span>\u817f\u90e8\u53ef\u4fdd\u8bc1\u6d3b\u52a8\u7a7a\u95f4<a class=\"headerlink\" href=\"#id3\" title=\"Link to this heading\">\uf0c1</a></h2>", "a[href=\"#id1\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.7 </span>\u5173\u8282\u6d3b\u52a8\u8303\u56f4\u8bf4\u660e<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p>\u4e0b\u8868\u89d2\u5ea6\u503c\u6309 0.5\u00b0 \u7cbe\u5ea6\u5c31\u8fd1\u820d\u5165\u3002\u89d2\u5ea6\u524d\u7684\u6b63\u8d1f\u53f7\u8868\u793a\u5173\u8282\u7ed5\u5bf9\u5e94\u8f74\u7684\u65cb\u8f6c\u65b9\u5411\uff0c\u6b63\u65b9\u5411\u6309\u53f3\u624b\u5b9a\u5219\u5224\u5b9a\uff1a\u53f3\u624b\u5927\u62c7\u6307\u6307\u5411\u8be5\u8f74\u6b63\u65b9\u5411\uff0c\u56db\u6307\u5f2f\u66f2\u65b9\u5411\u5373\u4e3a\u6b63\u65b9\u5411\uff08\u5373\u89d2\u5ea6\u589e\u5927\u65b9\u5411\uff09\u3002</p><p>\u5173\u8282\u540d\u79f0\u4e2d\u7684 Roll / Pitch / Yaw \u5bf9\u5e94\u673a\u5668\u4eba\u672c\u4f53\u5750\u6807\u7cfb\u4e0b\u7684\u4e09\u4e2a\u65cb\u8f6c\u8f74\uff1a</p>"}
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
