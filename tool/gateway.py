"""Lets other devices in the house visit a console that Dolphin plays.

Dolphin's own network only lets the console call others. gcdev has a private network of two, the Mac and the console, and this opens its door to the whole Wi-Fi. The console is told that it has the Mac's address, so the address on the TV is the one that a phone can open.

A program says in its Cargo.toml that it wants visitors, and at which port: `visitors = 8080` under `[package.metadata]`. Such a program can call this Mac and nobody else."""
import contextlib
import ipaddress
import socket
import tomllib

from workspace import GAMES

from gcdev import lan
from gcdev.hw import my_ip

ANYBODY = '0.0.0.0'


def port_for_visitors(game):
    package = tomllib.loads((GAMES / game / 'Cargo.toml').read_text())['package']
    return package.get('metadata', {}).get('visitors')


@contextlib.contextmanager
def gateway(home, port):
    """The settings that Dolphin needs, and the address that the console can call this Mac at. When something else on the Mac has the port, both are missing and Dolphin's own network is used."""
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
        # In Dolphin, 11 is a network adapter whose cable ends in a socket.
        yield {'SerialPort1': 11, 'BBA_TAPSERVER_DESTINATION': home / 'cable'}, lan.US
    finally:
        network.close()
        door_to_this_mac.close()


def neighbour_of(address):
    """Another address of the same network, for our end of the cable. Only the console ever sees it."""
    last = ipaddress.ip_network(f'{address}/24', strict=False)[254]
    return str(last if str(last) != address else last - 1)
