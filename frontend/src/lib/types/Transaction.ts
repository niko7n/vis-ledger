interface Transaction {
  id: number;
  amount: number;
  booking_date: string;
  payee: string;
  purpose: string;
  tags?: string[];
}
