use soroban_sdk::{
    contract, contractimpl, contracttype, Address, Env, Map, String, Vec, symbol_short
};

#[derive(Clone)]
#[contracttype]
pub struct Group {
    pub id: u64,
    pub name: String,
    pub members: Vec<Address>,
    pub creator: Address,
    pub created_at: u64,
}

#[derive(Clone)]
#[contracttype]
pub struct Expense {
    pub id: u64,
    pub group_id: u64,
    pub title: String,
    pub amount: i128,
    pub paid_by: Address,
    pub participants: Vec<Address>,
    pub created_at: u64,
}

#[derive(Clone)]
#[contracttype]
pub struct Settlement {
    pub from: Address,
    pub to: Address,
    pub amount: i128,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    GroupCounter,
    ExpenseCounter,
    Group(u64),
    Expense(u64),
    UserGroups(Address),
    GroupExpenses(u64),
}

#[contract]
pub struct ExpenseContract;

#[contractimpl]
impl ExpenseContract {
    /// Initialize the contract
    pub fn initialize(env: Env) -> bool {
        // Check if already initialized
        if env.storage().instance().has(&DataKey::GroupCounter) {
            return false;
        }
        
        // Initialize counters
        env.storage().instance().set(&DataKey::GroupCounter, &0u64);
        env.storage().instance().set(&DataKey::ExpenseCounter, &0u64);
        
        true
    }

    /// Create a new expense group
    pub fn create_group(env: Env, creator: Address, name: String) -> u64 {
        creator.require_auth();
        
        // Get and increment group counter
        let mut group_counter: u64 = env.storage().instance()
            .get(&DataKey::GroupCounter)
            .unwrap_or(0);
        group_counter += 1;
        
        // Create group
        let group = Group {
            id: group_counter,
            name,
            members: Vec::from_array(&env, [creator.clone()]),
            creator: creator.clone(),
            created_at: env.ledger().timestamp(),
        };
        
        // Store group
        env.storage().persistent().set(&DataKey::Group(group_counter), &group);
        
        // Update user's groups
        let mut user_groups: Vec<u64> = env.storage().persistent()
            .get(&DataKey::UserGroups(creator.clone()))
            .unwrap_or(Vec::new(&env));
        user_groups.push_back(group_counter);
        env.storage().persistent().set(&DataKey::UserGroups(creator), &user_groups);
        
        // Update counter
        env.storage().instance().set(&DataKey::GroupCounter, &group_counter);
        
        group_counter
    }

    /// Add a member to a group
    pub fn add_member(env: Env, caller: Address, group_id: u64, new_member: Address) -> bool {
        caller.require_auth();
        
        // Get group
        let mut group: Group = env.storage().persistent()
            .get(&DataKey::Group(group_id))
            .unwrap();
        
        // Check if caller is group creator or existing member
        if group.creator != caller && !group.members.contains(&caller) {
            return false;
        }
        
        // Check if member already exists
        if group.members.contains(&new_member) {
            return false;
        }
        
        // Add member
        group.members.push_back(new_member.clone());
        env.storage().persistent().set(&DataKey::Group(group_id), &group);
        
        // Update new member's groups
        let mut user_groups: Vec<u64> = env.storage().persistent()
            .get(&DataKey::UserGroups(new_member.clone()))
            .unwrap_or(Vec::new(&env));
        user_groups.push_back(group_id);
        env.storage().persistent().set(&DataKey::UserGroups(new_member), &user_groups);
        
        true
    }

    /// Add an expense to a group
    pub fn add_expense(
        env: Env,
        caller: Address,
        group_id: u64,
        title: String,
        amount: i128,
        participants: Vec<Address>
    ) -> u64 {
        caller.require_auth();
        
        // Validate amount
        if amount <= 0 {
            panic!("Amount must be positive");
        }
        
        // Get group and verify caller is member
        let group: Group = env.storage().persistent()
            .get(&DataKey::Group(group_id))
            .unwrap();
        
        if !group.members.contains(&caller) {
            panic!("Caller is not a member of this group");
        }
        
        // Verify all participants are group members
        for participant in participants.iter() {
            if !group.members.contains(&participant) {
                panic!("All participants must be group members");
            }
        }
        
        // Get and increment expense counter
        let mut expense_counter: u64 = env.storage().instance()
            .get(&DataKey::ExpenseCounter)
            .unwrap_or(0);
        expense_counter += 1;
        
        // Create expense
        let expense = Expense {
            id: expense_counter,
            group_id,
            title,
            amount,
            paid_by: caller,
            participants,
            created_at: env.ledger().timestamp(),
        };
        
        // Store expense
        env.storage().persistent().set(&DataKey::Expense(expense_counter), &expense);
        
        // Update group expenses
        let mut group_expenses: Vec<u64> = env.storage().persistent()
            .get(&DataKey::GroupExpenses(group_id))
            .unwrap_or(Vec::new(&env));
        group_expenses.push_back(expense_counter);
        env.storage().persistent().set(&DataKey::GroupExpenses(group_id), &group_expenses);
        
        // Update counter
        env.storage().instance().set(&DataKey::ExpenseCounter, &expense_counter);
        
        expense_counter
    }

    /// Calculate settlements for a group
    pub fn calculate_settlements(env: Env, group_id: u64) -> Vec<Settlement> {
        // Get group
        let group: Group = env.storage().persistent()
            .get(&DataKey::Group(group_id))
            .unwrap();
        
        // Get all expenses for this group
        let group_expenses: Vec<u64> = env.storage().persistent()
            .get(&DataKey::GroupExpenses(group_id))
            .unwrap_or(Vec::new(&env));
        
        // Calculate balances for each member
        let mut balances: Map<Address, i128> = Map::new(&env);
        
        // Initialize balances to 0
        for member in group.members.iter() {
            balances.set(member, 0);
        }
        
        // Process each expense
        for expense_id in group_expenses.iter() {
            let expense: Expense = env.storage().persistent()
                .get(&DataKey::Expense(expense_id))
                .unwrap();
            
            let share = expense.amount / expense.participants.len() as i128;
            
            // Add amount to payer's balance
            let current_balance = balances.get(expense.paid_by.clone()).unwrap_or(0);
            balances.set(expense.paid_by.clone(), current_balance + expense.amount);
            
            // Subtract share from each participant's balance
            for participant in expense.participants.iter() {
                let current_balance = balances.get(participant.clone()).unwrap_or(0);
                balances.set(participant, current_balance - share);
            }
        }
        
        // Generate settlements to minimize transactions
        let mut settlements = Vec::new(&env);
        let mut debtors: Vec<(Address, i128)> = Vec::new(&env);
        let mut creditors: Vec<(Address, i128)> = Vec::new(&env);
        
        // Separate debtors and creditors
        for member in group.members.iter() {
            let balance = balances.get(member.clone()).unwrap_or(0);
            if balance < 0 {
                debtors.push_back((member, balance.abs()));
            } else if balance > 0 {
                creditors.push_back((member, balance));
            }
        }
        
        // Match debtors with creditors
        let mut creditor_index = 0;
        for (debtor, mut debt_amount) in debtors.iter() {
            while debt_amount > 0 && creditor_index < creditors.len() {
                let (creditor, credit_amount) = creditors.get(creditor_index).unwrap();
                let settle_amount = debt_amount.min(credit_amount);
                
                if settle_amount > 0 {
                    settlements.push_back(Settlement {
                        from: debtor.clone(),
                        to: creditor.clone(),
                        amount: settle_amount,
                    });
                    
                    debt_amount -= settle_amount;
                    let remaining_credit = credit_amount - settle_amount;
                    
                    // Update creditor's remaining amount
                    creditors.set(creditor_index, (creditor.clone(), remaining_credit));
                    
                    // Move to next creditor if this one is fully settled
                    if remaining_credit == 0 {
                        creditor_index += 1;
                    }
                }
            }
        }
        
        settlements
    }

    /// Get group information
    pub fn get_group(env: Env, group_id: u64) -> Group {
        env.storage().persistent()
            .get(&DataKey::Group(group_id))
            .unwrap()
    }

    /// Get expense information
    pub fn get_expense(env: Env, expense_id: u64) -> Expense {
        env.storage().persistent()
            .get(&DataKey::Expense(expense_id))
            .unwrap()
    }

    /// Get all groups for a user
    pub fn get_user_groups(env: Env, user: Address) -> Vec<u64> {
        env.storage().persistent()
            .get(&DataKey::UserGroups(user))
            .unwrap_or(Vec::new(&env))
    }

    /// Get all expenses for a group
    pub fn get_group_expenses(env: Env, group_id: u64) -> Vec<u64> {
        env.storage().persistent()
            .get(&DataKey::GroupExpenses(group_id))
            .unwrap_or(Vec::new(&env))
    }

    /// Get total expenses for a group
    pub fn get_group_total(env: Env, group_id: u64) -> i128 {
        let group_expenses: Vec<u64> = env.storage().persistent()
            .get(&DataKey::GroupExpenses(group_id))
            .unwrap_or(Vec::new(&env));
        
        let mut total = 0i128;
        for expense_id in group_expenses.iter() {
            let expense: Expense = env.storage().persistent()
                .get(&DataKey::Expense(expense_id))
                .unwrap();
            total += expense.amount;
        }
        
        total
    }
}