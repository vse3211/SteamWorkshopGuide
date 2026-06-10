using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Data;
using System.Windows.Documents;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Navigation;
using System.Windows.Shapes;

namespace SteamWorkshopGuide;

/// <summary>
/// Interaction logic for MainWindow.xaml
/// </summary>
public partial class MainWindow : Window, INotifyPropertyChanged
{
    public MainWindow()
    {
        InitializeComponent();
        this.DataContext = this;
    }
    
    private void Window_Activated(object sender, EventArgs e)
    {
        string text = Clipboard.GetText();
        if (text.Contains("steamcommunity.com")) Link = text;
    }

    private void OpenInSteam(object obj, RoutedEventArgs routedEventArgs)
    {
        // steam://openurl/%%
        Process.Start(new ProcessStartInfo
        {
            FileName = $"steam://openurl/{Link}",
            UseShellExecute = true // Обязательно для .NET Core / .NET 5+
        });
    }
    
    private string _link;
    public string Link
    {
        get { return _link; }
        set
        {
            _link = value;
            if (value.Contains("steamcommunity.com") || !String.IsNullOrWhiteSpace(value)) ButtonVisibility = Visibility.Visible;
            else ButtonVisibility = Visibility.Hidden;
            OnPropertyChanged("Link");
        }
    }
    private Visibility _buttonVisibility = Visibility.Hidden;
    public Visibility ButtonVisibility
    {
        get { return _buttonVisibility; }
        set
        {
            _buttonVisibility = value;
            OnPropertyChanged("ButtonVisibility");
        }
    }
    
    public event PropertyChangedEventHandler PropertyChanged;
    public void OnPropertyChanged([CallerMemberName]string prop = "")
    {
        if (PropertyChanged != null)
            PropertyChanged(this, new PropertyChangedEventArgs(prop));
    }
}