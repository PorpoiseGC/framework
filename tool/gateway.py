"""Lets other devices in the house open the web page of a program that runs in Dolphin.

Dolphin's own network lets the console call others, but not the other way round. gcdev has a private network with only the Mac and the console, and this forwards one port of the Mac to it. The program gets the Mac's address, so the address on the TV is the one that a phone can open.

The program names its port in its Cargo.toml: `visitors = 8080` under `[package.metadata]`. The console can then call this Mac and no other device."""
import contextlib
import ipaddress
import socket
import tomllib

from workspace import home

from gcdev import lan
from gcdev.hw import my_ip

ANYBODY = '0.0.0.0'


def port_for_visitors(game):
    package = tomllib.loads((home(game) / 'Cargo.toml').read_text())['package']
    return package.get('metadata', {}).get('visitors')


@contextlib.contextmanager
def gateway(home, port):
    """Yields the settings for Dolphin, and the address at which the console reaches this Mac. When another program uses the port, both are empty, and Dolphin's own network is used."""
    mac = my_ip(None)
    try:
        door = socket.create_server((ANYBODY, port), backlog=16)
    except OSError:
        print(f'Something else on this Mac uses port {port}, so a phone cannot open the page.', flush=True)
        yield {}, None
        return
    lan.THEM, lan.US = mac, neighbour_of(mac)
    network = lan.Lan(home / 'cable', console_port=port)
    door_to_this_mac, network.door = network.door, door
    try:
        # In Dolphin, 11 is a network adapter that is connected to a socket of the Mac.
        yield {'SerialPort1': 11, 'BBA_TAPSERVER_DESTINATION': home / 'cable'}, lan.US
    finally:
        network.close()
        door_to_this_mac.close()


def neighbour_of(address):
    """Returns another address of the same network, for the Mac's end of the connection. Only the console sees it."""
    last = ipaddress.ip_network(f'{address}/24', strict=False)[254]
    return str(last if str(last) != address else last - 1)
