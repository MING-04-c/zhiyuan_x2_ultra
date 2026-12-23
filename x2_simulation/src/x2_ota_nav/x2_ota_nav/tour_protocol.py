"""Protobuf subset of X2 soc0 v1.1.4 task_engine_interface, for ROS byte arrays."""
import math
from google.protobuf import descriptor_pb2, descriptor_pool, message_factory


def _messages():
    schema = descriptor_pb2.FileDescriptorProto(name='x2_tours.proto', syntax='proto3')
    field = descriptor_pb2.FieldDescriptorProto

    def message(name, *fields):
        msg = schema.message_type.add(name=name)
        for number, key, kind in fields:
            item = msg.field.add(name=key, number=number, label=field.LABEL_OPTIONAL)
            if isinstance(kind, str):
                item.type = field.TYPE_MESSAGE
                item.type_name = '.' + kind.strip('[]')
                if kind.endswith('[]'):
                    item.label = field.LABEL_REPEATED
            else:
                item.type = kind

    # Enums use int32 on the wire. Omitted fields (paths, etc.) are
    # retained by protobuf and never sent back as an edited configuration.
    u64, text = field.TYPE_UINT64, field.TYPE_STRING
    message('Empty')
    message('TaskFixLineIntro', (1, 'map_id', u64), (2, 'task_id', u64),
            (3, 'cmd', field.TYPE_INT32))
    message('ListQuery', (1, 'type', field.TYPE_INT32), (2, 'map_id', u64), (3, 'task_id', u64))
    message('TaskEngineRequest', (2, 'id', field.TYPE_UINT32), (3, 'source', text),
            (20, 'task_stop', 'Empty'), (26, 'task_pause', 'Empty'), (27, 'task_resume', 'Empty'),
            (28, 'task_fix_line_intro', 'TaskFixLineIntro'),
            (31, 'task_get_fix_line_intro_task_list_with_map_id', 'ListQuery'))
    message('SiteAction', (1, 'mc_action_id', field.TYPE_UINT32), (3, 'voice', text),
            (5, 'mc_preset_motion_id', field.TYPE_INT32), (9, 'voice_motion', text))
    message('Vec3', (1, 'x', field.TYPE_DOUBLE), (2, 'y', field.TYPE_DOUBLE),
            (3, 'z', field.TYPE_DOUBLE))
    message('Quaternion', (1, 'x', field.TYPE_DOUBLE), (2, 'y', field.TYPE_DOUBLE),
            (3, 'z', field.TYPE_DOUBLE), (4, 'w', field.TYPE_DOUBLE))
    message('SE3Pose', (1, 'position', 'Vec3'), (2, 'orientation', 'Quaternion'))
    message('CommentSiteInfo', (1, 'comment_id', u64), (2, 'pose', 'SE3Pose'),
            (4, 'site_actions', 'SiteAction[]'),
            (5, 'site_name', text))
    message('FixLineIntroTaskParams', (2, 'map_id', u64), (3, 'map_name', text),
            (4, 'params_id', u64), (5, 'params_name', text),
            (7, 'comment_sites_info', 'CommentSiteInfo[]'))
    message('ListResponse', (1, 'list', 'FixLineIntroTaskParams[]'))
    message('TaskEngineResponse', (2, 'id', field.TYPE_UINT32), (3, 'code', field.TYPE_INT32),
            (6, 'get_fix_line_intro_task_list_with_map_id_rsp', 'ListResponse'),
            (30, 'error_message', text))
    pool = descriptor_pool.DescriptorPool()
    pool.Add(schema)

    def resolve(name):
        descriptor = pool.FindMessageTypeByName(name)
        if hasattr(message_factory, 'GetMessageClass'):
            return message_factory.GetMessageClass(descriptor)
        return message_factory.MessageFactory(pool).GetPrototype(descriptor)

    return resolve('TaskEngineRequest'), resolve('TaskEngineResponse')


Request, Response = _messages()
LIST_FIELD = 'get_fix_line_intro_task_list_with_map_id_rsp'


def request(number, command, map_id, task_id=None):
    msg = Request(id=number, source='x2-missions')
    if command in ('list', 'detail'):
        query = msg.task_get_fix_line_intro_task_list_with_map_id
        query.type = 2 if command == 'detail' else 0
        if command == 'detail':
            query.task_id = int(task_id)
        else:
            query.map_id = int(map_id)
    elif command == 'start':
        msg.task_fix_line_intro.map_id = int(map_id)
        msg.task_fix_line_intro.task_id = int(task_id)
        msg.task_fix_line_intro.cmd = 0  # COMMAND_START
    elif command in ('pause', 'resume', 'stop'):
        getattr(msg, 'task_' + command).SetInParent()
    else:
        raise ValueError(command)
    return msg.SerializeToString()


def catalog(response, map_id):
    if response.code or not response.HasField(LIST_FIELD):
        raise ValueError(response.error_message or '未收到导览列表字段')
    entries = {}
    for item in getattr(response, LIST_FIELD).list:
        if str(item.map_id) != map_id or not item.params_id:
            continue
        key = str(item.params_id)
        if key in entries:
            raise ValueError('导览任务 ID 重复，请刷新')
        sites = []
        for site in item.comment_sites_info:
            actions = [a.voice or a.voice_motion or '机载动作' for a in site.site_actions]
            point = None
            if site.HasField('pose') and site.pose.HasField('position'):
                pos, q = site.pose.position, site.pose.orientation
                angle = math.atan2(2*(q.w*q.z+q.x*q.y), 1-2*(q.y*q.y+q.z*q.z))
                if all(math.isfinite(v) for v in (pos.x, pos.y, angle)):
                    point = dict(x=pos.x, y=pos.y, yaw_deg=math.degrees(angle),
                                 label=str(site.comment_id))
            sites.append(dict(id=str(site.comment_id), name=site.site_name,
                              actions=actions, point=point))
        entries[key] = dict(id=key, map=map_id, name=item.params_name or key, sites=sites)
    return entries
