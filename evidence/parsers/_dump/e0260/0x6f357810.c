
void FUN_6f357810(int param_1,int param_2)

{
  int *in_ECX;
  
  if (param_2 != 0) {
    (**(code **)(*in_ECX + 8))(0x40060064);
    (**(code **)(*in_ECX + 8))(0x40060065,0x40060065,param_1);
    (**(code **)(*in_ECX + 8))(0x40060066,0x40060066,param_1);
    (**(code **)(*(int *)in_ECX[0xef] + 8))(0x400500cd,0x400500cd,param_1);
    FUN_6f36d530(param_1);
    FUN_6f0a2570(*(undefined4 *)(param_1 + 0x34));
    FUN_6f3acbd0(0x40060064,0x40060064,param_1);
    FUN_6f3acbd0(0x40060066,0x40060066,param_1);
    FUN_6f392200(param_1);
    return;
  }
  FUN_6f056e00(0x40060064,param_1);
  FUN_6f056e00(0x40060065,param_1);
  FUN_6f056e00(0x40060066,param_1);
  FUN_6f056e00(0x400500cd,param_1);
  FUN_6f36d530(param_1);
  FUN_6f0a2570(*(undefined4 *)(param_1 + 0x34));
  FUN_6f3b6590(0x40060064,param_1);
  FUN_6f3b6590(0x40060066,param_1);
  FUN_6f391780();
  return;
}

