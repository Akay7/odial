// A touchpad that only exists in software, for tests of odial on computers of GitHub. Windows takes
// it for the one of the ProArt PX13. It runs in user mode, below MsHidUmdf.sys of Windows.
//
// A test connects to the pipe and sends messages. Each one is a report from the touchpad, or `q`
// alone to only ask. The answer has the feature reports that were set since the last one: each is
// its length in one byte, and then what it begins with.

#define WIN32_LEAN_AND_MEAN
#define WIN32_NO_STATUS
#include <windows.h>
#undef WIN32_NO_STATUS
#include <ntstatus.h>
#include <sddl.h>
#include <wdf.h>
#include <hidport.h>

#include "certification.h"
#include "descriptor.h"

#define PIPE L"\\\\.\\pipe\\odial-virtual-touchpad"
#define MOST_REPORTS 256
#define LONGEST_REPORT 64
#define SHOWN_OF_FEATURE 8

typedef struct {
    BYTE length;
    BYTE data[LONGEST_REPORT];
} Report;

// There is only ever one touchpad.
static CRITICAL_SECTION lock, delivering;
static WDFQUEUE reads;
static HANDLE thread;
static volatile LONG ending;
// A ring of what Windows has not asked for yet.
static Report waiting[MOST_REPORTS];
static unsigned first, count;
static BYTE features[2048];
static DWORD features_length;
static BYTE input_mode;

static const HID_DESCRIPTOR hid = {
    sizeof(HID_DESCRIPTOR), HID_HID_DESCRIPTOR_TYPE, HID_REVISION, 0, 1,
    { { HID_REPORT_DESCRIPTOR_TYPE, sizeof(report_descriptor) } },
};

static NTSTATUS answer(WDFREQUEST request, const void *data, size_t length, BOOL may_cut)
{
    void *buffer;
    size_t room;
    NTSTATUS status = WdfRequestRetrieveOutputBuffer(request, may_cut ? 1 : length, &buffer, &room);
    if (!NT_SUCCESS(status)) return status;
    if (length > room) length = room;
    memcpy(buffer, data, length);
    WdfRequestSetInformation(request, length);
    return STATUS_SUCCESS;
}

// Gives Windows the reports, as far as it asks for them. Only one thread at a time, so that they
// stay in order. Windows can ask for the next one from within, which this lock allows.
static void deliver(void)
{
    EnterCriticalSection(&delivering);
    for (;;) {
        WDFREQUEST request = NULL;
        Report report = { 0 };
        EnterCriticalSection(&lock);
        BOOL has_both = count > 0 && NT_SUCCESS(WdfIoQueueRetrieveNextRequest(reads, &request));
        if (has_both) {
            report = waiting[first];
            first = (first + 1) % MOST_REPORTS;
            count--;
        }
        LeaveCriticalSection(&lock);
        if (!has_both) break;
        WdfRequestComplete(request, answer(request, report.data, report.length, FALSE));
    }
    LeaveCriticalSection(&delivering);
}

static void add(const BYTE *data, DWORD length)
{
    EnterCriticalSection(&lock);
    if (count < MOST_REPORTS) {
        Report *report = &waiting[(first + count++) % MOST_REPORTS];
        report->length = (BYTE)length;
        memcpy(report->data, data, length);
    }
    LeaveCriticalSection(&lock);
    deliver();
}

static DWORD WINAPI serve(void *nothing)
{
    (void)nothing;
    SECURITY_ATTRIBUTES security = { sizeof(security) };
    // Administrators, which the test is, and the account of this process.
    if (!ConvertStringSecurityDescriptorToSecurityDescriptorW(
            L"D:(A;;GA;;;BA)(A;;GA;;;SY)(A;;GA;;;LS)", SDDL_REVISION_1,
            &security.lpSecurityDescriptor, NULL))
        return 1;
    HANDLE pipe = CreateNamedPipeW(
        PIPE, PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
        PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_REJECT_REMOTE_CLIENTS, 1,
        sizeof(features), LONGEST_REPORT, 0, &security);
    LocalFree(security.lpSecurityDescriptor);
    if (pipe == INVALID_HANDLE_VALUE) return 1;
    while (!ending) {
        if (!ConnectNamedPipe(pipe, NULL) && GetLastError() != ERROR_PIPE_CONNECTED) {
            // Somebody has connected and left already.
            DisconnectNamedPipe(pipe);
            continue;
        }
        BYTE message[LONGEST_REPORT];
        DWORD length;
        while (!ending && ReadFile(pipe, message, sizeof(message), &length, NULL) && length > 0) {
            if (!(length == 1 && message[0] == 'q')) add(message, length);
            BYTE copy[sizeof(features)];
            EnterCriticalSection(&lock);
            DWORD size = features_length;
            memcpy(copy, features, size);
            features_length = 0;
            LeaveCriticalSection(&lock);
            // Never empty, so that the test has something to read.
            if (size == 0) copy[size++] = 0;
            if (!WriteFile(pipe, copy, size, &length, NULL)) break;
        }
        DisconnectNamedPipe(pipe);
    }
    CloseHandle(pipe);
    return 0;
}

static NTSTATUS set_feature(WDFREQUEST request)
{
    BYTE *data;
    size_t length;
    NTSTATUS status = WdfRequestRetrieveInputBuffer(request, 1, &data, &length);
    if (!NT_SUCCESS(status)) return status;
    BYTE shown = (BYTE)min(length, SHOWN_OF_FEATURE);
    EnterCriticalSection(&lock);
    if (data[0] == 3 && length > 1) input_mode = data[1];
    if (features_length + 1 + shown <= sizeof(features)) {
        features[features_length++] = shown;
        memcpy(features + features_length, data, shown);
        features_length += shown;
    }
    LeaveCriticalSection(&lock);
    WdfRequestSetInformation(request, length);
    return STATUS_SUCCESS;
}

static NTSTATUS get_feature(WDFREQUEST request)
{
    BYTE *number;
    NTSTATUS status = WdfRequestRetrieveInputBuffer(request, 1, &number, NULL);
    if (!NT_SUCCESS(status)) return status;
    BYTE report[1 + sizeof(certification)] = { *number };
    switch (*number) {
    case 2: // At most 5 fingers.
        report[1] = 5;
        return answer(request, report, 2, TRUE);
    case 3:
        report[1] = input_mode;
        return answer(request, report, 2, TRUE);
    case 7: // Pressed like one button.
        return answer(request, report, 2, TRUE);
    case 8:
        memcpy(report + 1, certification, sizeof(certification));
        return answer(request, report, sizeof(report), TRUE);
    default:
        return STATUS_INVALID_PARAMETER;
    }
}

static EVT_WDF_IO_QUEUE_IO_DEVICE_CONTROL on_control;
static void on_control(
    WDFQUEUE queue, WDFREQUEST request, size_t out, size_t in, ULONG code)
{
    (void)queue, (void)out, (void)in;
    NTSTATUS status;
    switch (code) {
    case IOCTL_HID_GET_DEVICE_DESCRIPTOR:
        status = answer(request, &hid, sizeof(hid), FALSE);
        break;
    case IOCTL_HID_GET_DEVICE_ATTRIBUTES: {
        HID_DEVICE_ATTRIBUTES attributes = { sizeof(attributes), 0x2808, 0x0357, 0x0100 };
        status = answer(request, &attributes, sizeof(attributes), FALSE);
        break;
    }
    case IOCTL_HID_GET_REPORT_DESCRIPTOR:
        status = answer(request, report_descriptor, sizeof(report_descriptor), FALSE);
        break;
    case IOCTL_HID_GET_STRING:
        status = answer(request, L"ASCF1A03", sizeof(L"ASCF1A03"), TRUE);
        break;
    case IOCTL_HID_READ_REPORT:
        status = WdfRequestForwardToIoQueue(request, reads);
        if (NT_SUCCESS(status)) {
            deliver();
            return;
        }
        break;
    case IOCTL_UMDF_HID_SET_FEATURE:
        status = set_feature(request);
        break;
    case IOCTL_UMDF_HID_GET_FEATURE:
        status = get_feature(request);
        break;
    case IOCTL_HID_ACTIVATE_DEVICE:
    case IOCTL_HID_DEACTIVATE_DEVICE:
        status = STATUS_SUCCESS;
        break;
    default:
        status = STATUS_NOT_IMPLEMENTED;
    }
    WdfRequestComplete(request, status);
}

static EVT_WDF_OBJECT_CONTEXT_CLEANUP on_cleanup;
static void on_cleanup(WDFOBJECT device)
{
    (void)device;
    InterlockedExchange(&ending, 1);
    if (!thread) return;
    // Again and again, because it may not be waiting yet.
    while (WaitForSingleObject(thread, 50) == WAIT_TIMEOUT) CancelSynchronousIo(thread);
    CloseHandle(thread);
    thread = NULL;
}

static EVT_WDF_DRIVER_DEVICE_ADD on_device;
static NTSTATUS on_device(WDFDRIVER driver, PWDFDEVICE_INIT init)
{
    (void)driver;
    // The function driver is MsHidUmdf.sys.
    WdfFdoInitSetFilter(init);
    WDF_OBJECT_ATTRIBUTES attributes;
    WDF_OBJECT_ATTRIBUTES_INIT(&attributes);
    attributes.EvtCleanupCallback = on_cleanup;
    WDFDEVICE device;
    NTSTATUS status = WdfDeviceCreate(&init, &attributes, &device);
    if (!NT_SUCCESS(status)) return status;

    WDF_IO_QUEUE_CONFIG config;
    WDF_IO_QUEUE_CONFIG_INIT_DEFAULT_QUEUE(&config, WdfIoQueueDispatchParallel);
    config.EvtIoDeviceControl = on_control;
    status = WdfIoQueueCreate(device, &config, WDF_NO_OBJECT_ATTRIBUTES, NULL);
    if (!NT_SUCCESS(status)) return status;
    WDF_IO_QUEUE_CONFIG_INIT(&config, WdfIoQueueDispatchManual);
    status = WdfIoQueueCreate(device, &config, WDF_NO_OBJECT_ATTRIBUTES, &reads);
    if (!NT_SUCCESS(status)) return status;

    ending = 0;
    first = count = 0;
    features_length = 0;
    thread = CreateThread(NULL, 0, serve, NULL, 0, NULL);
    return thread ? STATUS_SUCCESS : STATUS_INSUFFICIENT_RESOURCES;
}

DRIVER_INITIALIZE DriverEntry;
NTSTATUS DriverEntry(PDRIVER_OBJECT object, PUNICODE_STRING path)
{
    InitializeCriticalSection(&lock);
    InitializeCriticalSection(&delivering);
    WDF_DRIVER_CONFIG config;
    WDF_DRIVER_CONFIG_INIT(&config, on_device);
    return WdfDriverCreate(object, path, WDF_NO_OBJECT_ATTRIBUTES, &config, WDF_NO_HANDLE);
}
