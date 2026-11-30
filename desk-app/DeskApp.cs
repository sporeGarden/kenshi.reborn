using System;
using System.Diagnostics;
using System.IO;
using System.Net.Sockets;
using System.Threading;

class Desk
{
    static string Python = @"C:\Users\mokke\AppData\Local\Programs\Python\Python312\python.exe";
    static string Planner = @"C:\Users\mokke\Desktop\KenshiReborn\data\planner";
    static string Edge = @"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
    static string Url = "http://127.0.0.1:8765/desk.html";

    static bool PortOpen()
    {
        try
        {
            using (var client = new TcpClient())
            {
                var wait = client.BeginConnect("127.0.0.1", 8765, null, null);
                if (!wait.AsyncWaitHandle.WaitOne(400)) return false;
                client.EndConnect(wait);
                return true;
            }
        }
        catch
        {
            return false;
        }
    }

    static void Main()
    {
        if (!PortOpen())
        {
            var server = new ProcessStartInfo();
            server.FileName = Python;
            server.Arguments = "-m http.server 8765 --bind 127.0.0.1";
            server.WorkingDirectory = Planner;
            server.UseShellExecute = false;
            server.CreateNoWindow = true;
            Process.Start(server);
            for (int i = 0; i < 40 && !PortOpen(); i++) Thread.Sleep(250);
        }

        if (File.Exists(Edge))
            Process.Start(Edge, "--app=" + Url);
        else
            Process.Start(Url);
    }
}
